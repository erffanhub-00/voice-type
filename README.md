![VoiceType](assets/banner-jellykit.svg)

# voice-type

**فارسی: [README_fa.md](README_fa.md)**

Tiny offline voice typing for Windows. Press the shortcut or the microphone
button, speak, and your words appear where your cursor is — in Telegram, your
browser, Word, your editor, anywhere you type. Correct them with your own
keyboard and keep going.

No account, no cloud, no subscription. Speech recognition runs on your
computer with [TinyASR](https://github.com/dkaraush/tinyasr), Telegram's
open-source on-device engine.

## How it works

A small floating bar lives on your screen with exactly three buttons:

- **Settings** — download and enable the languages you want
- **Language** — switch between your active languages
- **Microphone** — start dictation; press again to stop

Stopping never closes the bar. Fix a word with your keyboard, put the cursor
where you want, and dictate again.

The shortcut (default `Ctrl + Alt + Space`) starts and stops dictation from
anywhere, exactly like Windows voice typing — but with Persian and 70+
languages, fully offline after a one-time language download.

## Languages

Open Settings and download only the languages you need, about 30 MB each.
Pick several at once: they queue up and install one after another, so you
can walk away. Disable a language any time and re-enable it whenever you
want. Live text
shows in the bar while you speak; finished sentences are typed at your
cursor with punctuation.

## Privacy

- Audio never leaves your computer
- No account, no history, no tracking
- The microphone is open only while you dictate, and the bar and tray icon
  show it clearly
- The only network use is a language download or an update check you asked for

## Download

Get the portable zip from
[Releases](https://github.com/erffanhub-00/voice-type/releases), unzip it
anywhere, and run `VoiceType.exe`. Nothing is installed: settings and
downloaded languages live in the `data` folder beside the executable, so
the whole folder can move or be deleted as one.

Windows may warn about an unsigned app on first run: choose
**More info → Run anyway**.

Updates are one click: **Settings → General → Check for updates**. The app
downloads the new version, restarts itself, and your settings and languages
stay exactly as they were. Right-click the tray icon to hide or show the
floating bar without quitting.

## Build from source

```powershell
python scripts/make-icons.py
cd src-tauri
cargo build --release
```

Requires Rust and the Tauri prerequisites for Windows.

## License

MIT — see [LICENSE](LICENSE). TinyASR and its models are Apache-2.0,
by Telegram / dkaraush.

---

## Me
[![Telegram](https://img.shields.io/badge/Telegram-erffan__hub-blue?style=for-the-badge&logo=telegram)](https://t.me/erffan_hub)
[![Twitter](https://img.shields.io/badge/Twitter-@Erffanhub__00-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/Erffanhub_00)
[![Gist](https://img.shields.io/badge/Gist-Profile-000000?style=for-the-badge&logo=github)](https://gist.github.com/erffanhub-00)
[![Github](https://img.shields.io/badge/Github-Profile-000000?style=for-the-badge&logo=github)](https://github.com/erffanhub-00)
