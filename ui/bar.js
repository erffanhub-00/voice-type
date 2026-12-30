const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();
const { LogicalSize, LogicalPosition } = window.__TAURI__.window;

const $ = (id) => document.getElementById(id);
const BAR_WIDTH = 224;
let state = null;
let phase = "idle";
let noticeTimer = null;
let lastHeight = 0;
let lastLanguage = null;

// Grow upward: the pill stays where the user put it, cards open above it.
async function fitHeight() {
  const h = Math.ceil($("wrap").getBoundingClientRect().height);
  if (!h || h === lastHeight) return;
  const delta = lastHeight ? h - lastHeight : 0;
  lastHeight = h;
  try {
    if (delta) {
      const pos = await win.outerPosition();
      const scale = await win.scaleFactor();
      await win.setPosition(
        new LogicalPosition(pos.x / scale, pos.y / scale - delta)
      );
    }
    await win.setSize(new LogicalSize(BAR_WIDTH, h));
  } catch (e) {}
}

function render() {
  if (!state) return;
  const listening = state.listening;
  $("settingsBtn").disabled = listening;
  $("langBtn").disabled = listening || state.enabled.length < 2;
  $("langBtn").title = state.currentName
    ? `${state.currentName} — click to switch language`
    : "No language yet — open Settings";
  const mic = $("micBtn");
  mic.classList.toggle("listening", listening && phase === "listening");
  mic.classList.toggle("loading", listening && phase === "loading");
  mic.title = listening ? "Stop dictation" : "Start dictation";
  mic.setAttribute("aria-label", mic.title);
  $("level").classList.toggle("show", listening && phase === "listening");
  const partial = $("partial");
  partial.classList.toggle("show", listening);
  if (!listening) partial.innerHTML = '<span class="placeholder">Listening…</span>';
  $("held").classList.toggle("show", !!state.heldText);
  $("heldText").textContent = state.heldText || "";
  if (lastLanguage && state.current !== lastLanguage && state.currentName) {
    showNotice(state.currentName);
  }
  lastLanguage = state.current;
  fitHeight();
}

function showNotice(message) {
  const el = $("notice");
  el.textContent = message;
  el.classList.add("show");
  fitHeight();
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => {
    el.classList.remove("show");
    fitHeight();
  }, 2600);
}

$("micBtn").addEventListener("click", () => invoke("toggle"));
$("langBtn").addEventListener("click", () => invoke("switch_language"));
$("settingsBtn").addEventListener("click", () => invoke("open_settings_cmd"));
$("copyHeld").addEventListener("click", async () => {
  await invoke("copy_held");
  showNotice("Copied");
});
$("clearHeld").addEventListener("click", () => invoke("clear_held"));

// Drag from the grip or any empty part of the pill — never from a button.
$("pill").addEventListener("mousedown", (e) => {
  if (e.button !== 0 || e.target.closest("button")) return;
  e.preventDefault();
  win.startDragging().catch(() => {});
});

listen("state", (e) => { state = e.payload; render(); });
listen("phase", (e) => { phase = e.payload; render(); });
listen("partial", (e) => {
  const el = $("partial");
  if (e.payload) {
    el.textContent = e.payload;
    el.scrollTop = el.scrollHeight;
  } else if (state && state.listening) {
    el.innerHTML = '<span class="placeholder">Listening…</span>';
  }
  fitHeight();
});
listen("level", (e) => {
  const bars = $("level").children;
  const level = Math.min(1, e.payload * 2.4);
  for (let i = 0; i < bars.length; i++) {
    const t = Math.max(0, Math.min(1, level * bars.length - i));
    bars[i].style.height = `${4 + t * 12}px`;
  }
});
listen("notice", (e) => showNotice(e.payload));

// Remember where the bar lives.
let moveTimer = null;
win.onMoved(({ payload }) => {
  clearTimeout(moveTimer);
  moveTimer = setTimeout(() => {
    invoke("save_bar_pos", { x: payload.x, y: payload.y });
  }, 400);
});

invoke("get_state").then((s) => { state = s; render(); });
