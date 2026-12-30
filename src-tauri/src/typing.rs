//! Typing committed text into the foreground app, and watching for the
//! user taking over (physical key or mouse) while dictating.
//!
//! Rules learned the hard way:
//! - Only final segments are typed, exactly once. No backspace revision.
//! - Control characters never reach the target app (Enter would send
//!   messages / run terminal commands), they become spaces.
//! - If the target app runs elevated and we do not, typing would be
//!   silently dropped by Windows, so we refuse and let the UI offer copy.

/// Strip control characters: newlines/tabs become single spaces.
pub fn sanitize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_space = false;
    for ch in text.chars() {
        if ch.is_control() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = ch == ' ';
        }
    }
    out
}

#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Security::{
        GetTokenInformation, TokenIntegrityLevel, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::{
        OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, IsWindow,
        PostThreadMessageW, SetForegroundWindow, SetWindowsHookExW, ShowWindow,
        UnhookWindowsHookEx, HHOOK, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, SW_HIDE,
        SW_SHOWNOACTIVATE, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_QUIT,
        WM_RBUTTONDOWN, WM_SYSKEYDOWN,
    };

    pub fn foreground() -> isize {
        unsafe { GetForegroundWindow().0 as isize }
    }

    pub fn is_window(hwnd: isize) -> bool {
        hwnd != 0 && unsafe { IsWindow(Some(HWND(hwnd as *mut _))).as_bool() }
    }

    /// Show a window without activating it. Tauri's `show()` activates,
    /// which steals the typing cursor from the user's text field.
    pub fn show_no_activate(hwnd: isize) {
        unsafe {
            let _ = ShowWindow(HWND(hwnd as *mut _), SW_SHOWNOACTIVATE);
        }
    }

    pub fn hide_window(hwnd: isize) {
        unsafe {
            let _ = ShowWindow(HWND(hwnd as *mut _), SW_HIDE);
        }
    }

    /// Give the typing cursor back to the window the user was writing in.
    pub fn focus_window(hwnd: isize) {
        if is_window(hwnd) {
            unsafe {
                let _ = SetForegroundWindow(HWND(hwnd as *mut _));
            }
        }
    }

    fn integrity_of_process(pid: u32) -> Option<u32> {
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut token = HANDLE::default();
            let ok = OpenProcessToken(process, TOKEN_QUERY, &mut token).is_ok();
            let _ = CloseHandle(process);
            if !ok {
                return None;
            }
            let mut needed = 0u32;
            let _ = GetTokenInformation(token, TokenIntegrityLevel, None, 0, &mut needed);
            let mut buf = vec![0u8; needed as usize];
            let ok = GetTokenInformation(
                token,
                TokenIntegrityLevel,
                Some(buf.as_mut_ptr() as *mut _),
                needed,
                &mut needed,
            )
            .is_ok();
            let _ = CloseHandle(token);
            if !ok || needed == 0 {
                return None;
            }
            let label = &*(buf.as_ptr() as *const TOKEN_MANDATORY_LABEL);
            let sid = label.Label.Sid;
            // Last sub-authority of the integrity SID is the level RID.
            let count = *((sid.0 as *const u8).add(1)) as usize;
            let auth = (sid.0 as *const u8).add(8) as *const u32;
            Some(*auth.add(count - 1))
        }
    }

    /// True when the foreground app is more privileged than us, so Windows
    /// would silently swallow our keystrokes.
    pub fn foreground_is_elevated() -> bool {
        unsafe {
            let hwnd = GetForegroundWindow();
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return false;
            }
            let mine = integrity_of_process(std::process::id());
            let theirs = integrity_of_process(pid);
            match (mine, theirs) {
                (Some(m), Some(t)) => t > m,
                _ => false,
            }
        }
    }

    /// Type text at the cursor of the foreground app, once.
    pub fn type_text(text: &str) -> Result<(), String> {
        let clean = super::sanitize(text);
        if clean.is_empty() {
            return Ok(());
        }
        let mut inputs: Vec<INPUT> = Vec::with_capacity(clean.encode_utf16().count() * 2);
        for unit in clean.encode_utf16() {
            for up in [false, true] {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VIRTUAL_KEY(0),
                            wScan: unit,
                            dwFlags: if up {
                                KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                            } else {
                                KEYEVENTF_UNICODE
                            },
                            time: 0,
                            dwExtraInfo: 0x5654_5950, // "VTYP": our own injected input
                        },
                    },
                });
            }
        }
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize != inputs.len() {
            return Err("Windows blocked typing into this app".into());
        }
        Ok(())
    }

    static USER_TOOK_OVER: AtomicBool = AtomicBool::new(false);
    static BAR_HWND: AtomicIsize = AtomicIsize::new(0);

    pub fn set_bar_hwnd(hwnd: isize) {
        BAR_HWND.store(hwnd, Ordering::SeqCst);
    }

    unsafe extern "system" fn keyboard_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 && (w.0 as u32 == WM_KEYDOWN || w.0 as u32 == WM_SYSKEYDOWN) {
            let info = &*(l.0 as *const KBDLLHOOKSTRUCT);
            // Ignore injected input (ours and other tools'); only real
            // physical keys mean the user took over.
            if info.flags.0 & 0x10 == 0 {
                USER_TOOK_OVER.store(true, Ordering::SeqCst);
            }
        }
        CallNextHookEx(None, code, w, l)
    }

    unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if code >= 0 && (w.0 as u32 == WM_LBUTTONDOWN || w.0 as u32 == WM_RBUTTONDOWN) {
            let info = &*(l.0 as *const MSLLHOOKSTRUCT);
            // A click anywhere except on our own bar means the user moved
            // the cursor or switched apps: stop and finalize.
            let bar = BAR_HWND.load(Ordering::SeqCst);
            let mut rect = windows::Win32::Foundation::RECT::default();
            let on_bar = bar != 0
                && windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd_of(bar), &mut rect)
                    .is_ok()
                && info.pt.x >= rect.left
                && info.pt.x < rect.right
                && info.pt.y >= rect.top
                && info.pt.y < rect.bottom;
            if !on_bar {
                USER_TOOK_OVER.store(true, Ordering::SeqCst);
            }
        }
        CallNextHookEx(None, code, w, l)
    }

    /// Watch for the user taking over. Installed only while dictating.
    pub struct TakeoverWatch {
        thread: Option<std::thread::JoinHandle<()>>,
        thread_id: u32,
    }

    impl TakeoverWatch {
        pub fn start() -> TakeoverWatch {
            USER_TOOK_OVER.store(false, Ordering::SeqCst);
            let (tx, rx) = std::sync::mpsc::channel::<u32>();
            let thread = std::thread::spawn(move || unsafe {
                let module = GetModuleHandleW(None).unwrap_or_default();
                let kb: Option<HHOOK> =
                    SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), Some(module.into()), 0)
                        .ok();
                let ms: Option<HHOOK> =
                    SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(module.into()), 0).ok();
                let _ = tx.send(windows::Win32::System::Threading::GetCurrentThreadId());
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {}
                if let Some(h) = kb {
                    let _ = UnhookWindowsHookEx(h);
                }
                if let Some(h) = ms {
                    let _ = UnhookWindowsHookEx(h);
                }
            });
            let thread_id = rx.recv().unwrap_or(0);
            TakeoverWatch {
                thread: Some(thread),
                thread_id,
            }
        }

        pub fn took_over(&self) -> bool {
            USER_TOOK_OVER.load(Ordering::SeqCst)
        }
    }

    impl Drop for TakeoverWatch {
        fn drop(&mut self) {
            if self.thread_id != 0 {
                unsafe {
                    let _ = PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
                }
            }
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    pub fn hwnd_of(raw: isize) -> HWND {
        HWND(raw as *mut _)
    }
}

#[cfg(windows)]
pub use imp::{
    focus_window, foreground, foreground_is_elevated, hide_window, is_window, set_bar_hwnd,
    show_no_activate, type_text, TakeoverWatch,
};

#[cfg(not(windows))]
mod stub {
    pub fn foreground() -> isize {
        0
    }
    pub fn foreground_is_elevated() -> bool {
        false
    }
    pub fn set_bar_hwnd(_hwnd: isize) {}
    pub fn is_window(_hwnd: isize) -> bool {
        false
    }
    pub fn show_no_activate(_hwnd: isize) {}
    pub fn hide_window(_hwnd: isize) {}
    pub fn focus_window(_hwnd: isize) {}
    pub fn type_text(_text: &str) -> Result<(), String> {
        Ok(())
    }
    pub struct TakeoverWatch;
    impl TakeoverWatch {
        pub fn start() -> TakeoverWatch {
            TakeoverWatch
        }
        pub fn took_over(&self) -> bool {
            false
        }
    }
}

#[cfg(not(windows))]
pub use stub::{
    focus_window, foreground, foreground_is_elevated, hide_window, is_window, set_bar_hwnd,
    show_no_activate, type_text, TakeoverWatch,
};
