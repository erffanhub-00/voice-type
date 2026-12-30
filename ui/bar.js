const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const win = window.__TAURI__.window.getCurrentWindow();
const LogicalSize = window.__TAURI__.window.LogicalSize;

const $ = (id) => document.getElementById(id);
let state = null;
let phase = "idle";
let noticeTimer = null;

function shortCode(code) {
  if (!code) return "—";
  return code.split(/[-_]/)[0].toUpperCase();
}

async function fitHeight() {
  const wrap = document.querySelector(".bar-wrap");
  const h = Math.ceil(wrap.getBoundingClientRect().height) + 2;
  try { await win.setSize(new LogicalSize(248, h)); } catch (e) {}
}

function render() {
  if (!state) return;
  $("langCode").textContent = shortCode(state.current);
  $("langBtn").title = state.currentName
    ? `Language: ${state.currentName} — click to switch`
    : "No language yet — open Settings";
  const listening = state.listening;
  $("settingsBtn").disabled = listening;
  $("langBtn").disabled = listening || state.enabled.length < 2;
  const mic = $("micBtn");
  mic.classList.toggle("listening", listening && phase === "listening");
  mic.classList.toggle("loading", listening && phase === "loading");
  $("micLabel").textContent = !listening
    ? "Speak"
    : phase === "loading"
      ? "Loading…"
      : "Stop";
  mic.title = listening ? "Stop dictation" : "Start dictation";
  $("level").classList.toggle("show", listening && phase === "listening");
  const partial = $("partial");
  partial.classList.toggle("show", listening);
  if (!listening) partial.innerHTML = '<span class="placeholder">Listening…</span>';
  const held = $("held");
  held.classList.toggle("show", !!state.heldText);
  $("heldText").textContent = state.heldText || "";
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
  }, 4200);
}

$("micBtn").addEventListener("click", () => invoke("toggle"));
$("langBtn").addEventListener("click", () => invoke("switch_language"));
$("settingsBtn").addEventListener("click", () => invoke("open_settings_cmd"));
$("copyHeld").addEventListener("click", async () => {
  await invoke("copy_held");
  showNotice("Copied");
});
$("clearHeld").addEventListener("click", () => invoke("clear_held"));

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
  const level = Math.min(1, e.payload * 2.2);
  for (let i = 0; i < bars.length; i++) {
    const threshold = (i + 1) / bars.length;
    bars[i].style.height = `${4 + Math.max(0, Math.min(1, level / threshold)) * 11}px`;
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
