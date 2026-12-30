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
  // Active download, then the queue in order, then enabled, then A–Z.
  const rank = (l) =>
    l.status === "downloading" ? 0 : l.status === "queued" ? 1 : l.enabled ? 2 : 3;
  rows.sort((a, b) =>
    rank(a) - rank(b) ||
    (a.queuePosition || 0) - (b.queuePosition || 0) ||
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
    if (lang.status === "downloading") {
      const pct = Math.round((lang.progress || 0) * 100);
      const bar = document.createElement("div");
      bar.className = "progress";
      bar.innerHTML = `<i style="width:${pct}%"></i>`;
      const label = document.createElement("span");
      label.className = "code";
      label.textContent = `${pct}%`;
      const cancel = document.createElement("button");
      cancel.className = "pill-btn off";
      cancel.textContent = "Cancel";
      cancel.addEventListener("click", () =>
        invoke("cancel_download", { code: lang.code }));
      row.append(bar, label, cancel);
    } else if (lang.status === "queued") {
      const label = document.createElement("span");
      label.className = "code";
      label.textContent = `Queued · ${lang.queuePosition}`;
      const cancel = document.createElement("button");
      cancel.className = "pill-btn off";
      cancel.textContent = "Cancel";
      cancel.addEventListener("click", () =>
        invoke("cancel_download", { code: lang.code }));
      row.append(label, cancel);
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
  const p = e.payload || {};
  if (p.error) {
    const error = $("error");
    error.textContent = p.error;
    error.classList.add("show");
    refresh();
  } else if (p.done || p.cancelled) {
    refresh();
  } else if (p.progress != null) {
    // Smooth progress without re-fetching everything.
    const lang = languages.find((l) => l.code === p.code);
    if (lang) {
      lang.progress = p.progress;
      lang.status = "downloading";
      renderLanguages();
    }
  }
});
listen("notice", (e) => {
  const error = $("error");
  error.textContent = e.payload;
  error.classList.add("show");
});

refresh();

document.querySelectorAll("[data-link]").forEach((b) =>
  b.addEventListener("click", () => invoke("open_link", { name: b.dataset.link })));

// One-button update: check → update → the app restarts itself.
let updateUrl = null;
$("updateBtn").addEventListener("click", () => {
  const btn = $("updateBtn");
  if (updateUrl) {
    btn.disabled = true;
    btn.textContent = "Downloading…";
    invoke("install_update", { downloadUrl: updateUrl });
  } else {
    btn.disabled = true;
    btn.textContent = "Checking…";
    $("updateStatus").textContent = "";
    invoke("check_update");
  }
});
listen("update", (e) => {
  const p = e.payload || {};
  const btn = $("updateBtn");
  const status = $("updateStatus");
  if (p.state === "uptodate") {
    updateUrl = null;
    btn.disabled = false;
    btn.textContent = "Check for updates";
    status.textContent = `You're on the latest version (${p.current}).`;
  } else if (p.state === "available") {
    updateUrl = p.downloadUrl;
    btn.disabled = false;
    btn.textContent = `Update to ${p.latest}`;
    const size = p.sizeMb > 0 ? ` · ${Math.round(p.sizeMb)} MB` : "";
    status.textContent = `Version ${p.latest} is available${size}. Your settings and languages stay.`;
  } else if (p.state === "downloading") {
    btn.textContent = `Downloading… ${Math.round((p.progress || 0) * 100)}%`;
  } else if (p.state === "restarting") {
    btn.textContent = "Restarting…";
    status.textContent = "Update installed. VoiceType is restarting.";
  } else if (p.state === "error") {
    updateUrl = null;
    btn.disabled = false;
    btn.textContent = "Check for updates";
    status.textContent = p.message || "Update failed.";
  }
});
