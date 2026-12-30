const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const $ = (id) => document.getElementById(id);
let state = null;
let languages = [];

function prettyShortcut(s) {
  return s.split("+").map((p) => p.charAt(0).toUpperCase() + p.slice(1)).join(" + ");
}

function renderLanguages() {
  const query = $("search").value.trim().toLowerCase();
  const list = $("langList");
  list.innerHTML = "";
  const rows = languages.filter(
    (l) => !query || l.name.toLowerCase().includes(query) || l.code.toLowerCase().includes(query)
  );
  // Enabled and downloading first, then alphabetical.
  rows.sort((a, b) =>
    (b.enabled - a.enabled) ||
    ((b.progress != null) - (a.progress != null)) ||
    a.name.localeCompare(b.name)
  );
  for (const lang of rows) {
    const row = document.createElement("div");
    row.className = "lang-row";
    const isCurrent = state && state.current === lang.code;
    row.innerHTML = `
      <span class="name"></span>
      ${isCurrent ? '<span class="current">Active</span>' : ""}
      <span class="code"></span>`;
    row.querySelector(".name").textContent = lang.name;
    row.querySelector(".code").textContent = lang.code;
    if (lang.progress != null && !lang.enabled) {
      const bar = document.createElement("div");
      bar.className = "progress";
      bar.innerHTML = `<i style="width:${Math.round(lang.progress * 100)}%"></i>`;
      const pill = document.createElement("button");
      pill.className = "pill-btn downloading";
      pill.disabled = true;
      pill.textContent = `${Math.round(lang.progress * 100)}%`;
      row.append(bar, pill);
    } else if (lang.enabled) {
      const pill = document.createElement("button");
      pill.className = "pill-btn off";
      pill.textContent = "Disable";
      pill.title = "Turn this language off. You can turn it back on any time.";
      pill.addEventListener("click", () =>
        invoke("set_language_enabled", { code: lang.code, enabled: false }));
      row.append(pill);
    } else {
      const pill = document.createElement("button");
      pill.className = "pill-btn";
      pill.textContent = lang.ready ? "Enable" : `Download · ${Math.round(lang.sizeMb)} MB`;
      pill.addEventListener("click", () =>
        invoke("set_language_enabled", { code: lang.code, enabled: true }));
      row.append(pill);
    }
    list.append(row);
  }
  if (!rows.length) {
    list.innerHTML = '<p class="hint">No language matches your search.</p>';
  }
}

function render() {
  if (!state) return;
  const select = $("shortcut");
  if (!select.options.length) {
    state.shortcuts.forEach((s, i) => {
      const opt = document.createElement("option");
      opt.value = i;
      opt.textContent = prettyShortcut(s);
      select.append(opt);
    });
  }
  select.value = state.shortcut;
  $("startToggle").classList.toggle("on", state.startWithWindows);
  $("version").textContent = `Version ${state.version}`;
  const error = $("error");
  error.textContent = state.shortcutError || "";
  error.classList.toggle("show", !!state.shortcutError);
  renderLanguages();
}

async function refresh() {
  state = await invoke("get_state");
  languages = await invoke("list_languages");
  render();
}

$("search").addEventListener("input", renderLanguages);
$("shortcut").addEventListener("change", (e) =>
  invoke("set_shortcut", { index: Number(e.target.value) }));
$("startToggle").addEventListener("click", () =>
  invoke("set_start_with_windows", { enabled: !(state && state.startWithWindows) }));

listen("state", () => refresh());
listen("download", (e) => {
  if (e.payload && e.payload.error) {
    const error = $("error");
    error.textContent = e.payload.error;
    error.classList.add("show");
  }
  refresh();
});
listen("notice", (e) => {
  const error = $("error");
  error.textContent = e.payload;
  error.classList.add("show");
});

refresh();

document.querySelectorAll("[data-link]").forEach((b) =>
  b.addEventListener("click", () => invoke("open_link", { name: b.dataset.link })));
