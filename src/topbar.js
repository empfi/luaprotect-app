(() => {
  if (window.top !== window || window.__lpTopbar) return;
  window.__lpTopbar = true;
  const MAC = __LP_MAC__;
  const H = 40;
  const HOME = __LP_HOME__;
  const KEY = 'lp-tabs:' + location.origin;
  const send = (m) => window.ipc.postMessage(m);

  const css = `
    :host{all:initial}
    .bar{position:fixed;inset:0 0 auto 0;height:${H}px;display:flex;align-items:stretch;
      background:#0b0b0f;border-bottom:1px solid rgba(255,255,255,.07);color:#f4f4f6;
      font:500 12.5px/1 -apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;
      user-select:none;-webkit-user-select:none;z-index:2147483647;padding-left:${MAC ? 78 : 12}px}
    .brand{display:flex;align-items:center;gap:8px;margin-right:8px;letter-spacing:-.01em;pointer-events:none;font-weight:600}
    .brand svg{width:15px;height:18px;stroke:none}
    .nav{display:flex;align-items:center;gap:2px;margin-right:10px}
    .tabs{display:flex;align-items:stretch;min-width:0;margin-left:4px;border-left:1px solid rgba(255,255,255,.07)}
    .tab{display:flex;align-items:center;gap:8px;flex:0 1 190px;min-width:96px;padding:0 8px 0 12px;cursor:default;
      color:rgba(255,255,255,.55);border-right:1px solid rgba(255,255,255,.07);position:relative;transition:background .12s,color .12s}
    .tab:hover{background:rgba(255,255,255,.04);color:#fff}
    .tab.on{background:rgba(255,255,255,.07);color:#fff;box-shadow:inset 0 -2px 0 var(--a)}
    .tab .ti{width:12px;height:14px;flex:none;opacity:.85;stroke:none}
    .tab .t{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
    .tab .x{width:18px;height:18px;border-radius:4px;opacity:0}
    .tab:hover .x,.tab.on .x{opacity:.7}
    .tab .x:hover{opacity:1;background:rgba(255,255,255,.12)}
    .add{align-self:center;margin-left:4px}
    .drag{flex:1;min-width:24px}
    .search span{flex:1;text-align:left}
    .search kbd{font:inherit;font-size:10.5px;opacity:.6}
    button{all:unset;box-sizing:border-box;width:28px;height:26px;display:grid;place-items:center;border-radius:6px;flex:none;
      color:rgba(255,255,255,.55);cursor:default;transition:background .12s,color .12s}
    button:hover{background:rgba(255,255,255,.08);color:#fff}
    button:active{background:rgba(255,255,255,.14)}
    button:focus-visible,.search:focus-visible{outline:2px solid var(--a);outline-offset:-2px}
    .search{all:unset;box-sizing:border-box;display:flex;align-items:center;gap:8px;height:26px;width:168px;margin:7px 8px 7px 0;padding:0 8px;
      border:1px solid rgba(255,255,255,.09);border-radius:7px;background:rgba(255,255,255,.03);color:rgba(255,255,255,.5);cursor:default}
    .search:hover{background:rgba(255,255,255,.07);color:#fff}
    svg{width:14px;height:14px;fill:none;stroke:currentColor;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}
    .win{display:flex}
    .win button{width:46px;height:100%;border-radius:0}
    .win .close:hover{background:#e5484d;color:#fff}
    .host{--a:#ef3b2d}
  `;
  const ic = (d, w) => `<svg viewBox="0 0 16 16"${w ? ` style="width:${w}px;height:${w}px"` : ''}>${d}</svg>`;
  // LuaProtect mark (see assets/mark.svg).
  const mark = (cls) => `<svg class="${cls}" viewBox="0 0 84 100"><defs><linearGradient id="md" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#60a5fa"/><stop offset="1" stop-color="#1d4ed8"/></linearGradient><linearGradient id="ml" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#bfdbfe"/><stop offset="1" stop-color="#3b82f6"/></linearGradient></defs><g fill="url(#md)"><rect width="30" height="100" rx="7"/><rect x="38" y="70" width="30" height="30" rx="7"/></g><path fill="url(#ml)" d="M38 0H54A30 30 0 0 1 54 60H38Z"/></svg>`;
  const html = `
    <div class="bar host" id="bar">
      <div class="brand">${mark('')}LuaProtect</div>
      <div class="nav">
        <button data-a="back" title="Back (Alt+Left)">${ic('<path d="M10 3 5 8l5 5"/>')}</button>
        <button data-a="forward" title="Forward (Alt+Right)">${ic('<path d="m6 3 5 5-5 5"/>')}</button>
        <button data-a="reload" title="Reload (${MAC ? 'Cmd' : 'Ctrl'}+R)">${ic('<path d="M13 8a5 5 0 1 1-1.6-3.7"/><path d="M13 2.5V5h-2.5"/>')}</button>
      </div>
      <div class="tabs" id="tabs"></div>
      <button class="add" id="add" title="New tab (${MAC ? 'Cmd' : 'Ctrl'}+T)">${ic('<path d="M8 3v10M3 8h10"/>')}</button>
      <div class="drag" id="drag"></div>
      <button class="search" id="search">${ic('<circle cx="7" cy="7" r="4"/><path d="m10 10 3 3"/>')}<span>Search</span><kbd>${MAC ? '&#8984; K' : 'Ctrl K'}</kbd></button>
      ${MAC ? '' : `<div class="win">
        <button data-a="min" title="Minimize">${ic('<path d="M3 8h10"/>')}</button>
        <button data-a="max" title="Maximize">${ic('<rect x="3" y="3" width="10" height="10" rx="1"/>')}</button>
        <button data-a="close" class="close" title="Close">${ic('<path d="m3.5 3.5 9 9m0-9-9 9"/>')}</button>
      </div>`}
    </div>`;

  // ---- tabs: {tabs:[{id,title,url}], active:id}, persisted per origin ----
  let st;
  const uid = () => Math.random().toString(36).slice(2, 9);
  const load = () => {
    try { const s = JSON.parse(localStorage.getItem(KEY)); if (s && s.tabs.length && s.tabs.some((t) => t.id === s.active)) return s; } catch (_) {}
    const t = { id: uid(), title: document.title || 'LuaProtect', url: location.href };
    return { tabs: [t], active: t.id };
  };
  const save = () => { try { localStorage.setItem(KEY, JSON.stringify(st)); } catch (_) {} };
  const cur = () => st.tabs.find((t) => t.id === st.active);
  let root, tabsEl;
  const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

  const render = () => {
    if (!tabsEl) return;
    tabsEl.innerHTML = st.tabs.map((t) => `<div class="tab${t.id === st.active ? ' on' : ''}" data-id="${t.id}" title="${esc(t.title)}">
      ${mark('ti')}<span class="t">${esc(t.title || 'LuaProtect')}</span>
      <button class="x" data-x="${t.id}" title="Close tab">${ic('<path d="m4.5 4.5 7 7m0-7-7 7"/>', 10)}</button></div>`).join('');
  };
  // Keep the active tab in step with the page as the SPA navigates.
  const sync = () => {
    const t = cur();
    const title = document.title || t.title;
    if (t.url !== location.href || t.title !== title) { t.url = location.href; t.title = title; save(); render(); }
  };
  const goto = (t) => { sync(); st.active = t.id; save(); if (t.url !== location.href) location.href = t.url; else render(); };
  const addTab = () => {
    sync();
    const t = { id: uid(), title: 'LuaProtect', url: HOME };
    st.tabs.push(t); goto(t);
  };
  const closeTab = (id) => {
    sync();
    const i = st.tabs.findIndex((t) => t.id === id);
    if (i < 0) return;
    if (st.tabs.length === 1) { st.tabs[0].url = HOME; st.tabs[0].title = 'LuaProtect'; save(); location.href = HOME; return; }
    const wasActive = id === st.active;
    st.tabs.splice(i, 1);
    if (wasActive) goto(st.tabs[Math.min(i, st.tabs.length - 1)]); else { save(); render(); }
  };
  const cycle = (d) => {
    sync();
    const i = st.tabs.findIndex((t) => t.id === st.active);
    goto(st.tabs[(i + d + st.tabs.length) % st.tabs.length]);
  };

  st = load();
  for (const m of ['pushState', 'replaceState']) {
    const o = history[m];
    history[m] = function () { const r = o.apply(this, arguments); sync(); return r; };
  }
  window.addEventListener('popstate', sync);
  window.addEventListener('hashchange', sync);

  const paletteKey = () => {
    const init = { key: 'k', code: 'KeyK', keyCode: 75, which: 75, ctrlKey: !MAC, metaKey: MAC, bubbles: true, cancelable: true };
    (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', init));
  };

  // Keyboard shortcuts (Cmd on macOS, Ctrl elsewhere).
  window.addEventListener('keydown', (e) => {
    if (!e.isTrusted) return;
    const mod = MAC ? e.metaKey : e.ctrlKey;
    const k = e.key.toLowerCase();
    let f = null;
    if (mod && !e.altKey && !e.shiftKey && k === 'r') f = () => send('reload');
    else if (mod && !e.altKey && !e.shiftKey && k === 't') f = addTab;
    else if (mod && !e.altKey && !e.shiftKey && k === 'w') f = () => closeTab(st.active);
    else if (e.ctrlKey && !e.altKey && e.key === 'Tab') f = () => cycle(e.shiftKey ? -1 : 1);
    else if (e.altKey && !mod && e.key === 'ArrowLeft') f = () => send('back');
    else if (e.altKey && !mod && e.key === 'ArrowRight') f = () => send('forward');
    else if (e.key === 'F11') f = () => send('fullscreen');
    if (f) { e.preventDefault(); e.stopPropagation(); f(); }
  }, true);

  const mount = () => {
    if (document.getElementById('lp-topbar')) return;
    const host = document.createElement('div');
    host.id = 'lp-topbar';
    root = host.attachShadow({ mode: 'open' });
    root.innerHTML = `<style>${css}</style>${html}`;
    document.documentElement.appendChild(host);
    tabsEl = root.getElementById('tabs');

    // The page lives in a fixed box below the bar so its own fixed headers and sidebars
    // line up under it instead of sliding behind it.
    const s = document.createElement('style');
    s.textContent = `html{overflow:hidden!important;background:#09090b}
      body{position:fixed!important;top:${H}px;left:0;right:0;bottom:0;margin:0!important;overflow:auto;transform:translateZ(0)}`;
    document.head.appendChild(s);

    new MutationObserver(sync).observe(document.head, { childList: true, subtree: true, characterData: true });
    sync(); render();

    const bar = root.getElementById('bar');
    bar.addEventListener('click', (e) => {
      const x = e.target.closest('[data-x]');
      if (x) return closeTab(x.dataset.x);
      const tab = e.target.closest('.tab');
      if (tab) return goto(st.tabs.find((t) => t.id === tab.dataset.id));
      const b = e.target.closest('button');
      if (!b) return;
      if (b.id === 'add') addTab();
      else if (b.id === 'search') paletteKey();
      else send(b.dataset.a);
    });
    const drag = root.getElementById('drag');
    bar.addEventListener('mousedown', (e) => { if (e.button === 0 && (e.target === drag || e.target === bar || e.target.classList.contains('brand'))) send('drag'); });
    bar.addEventListener('dblclick', (e) => { if (e.target === drag || e.target === bar) send('max'); });

    if (!MAC) {
      const dirs = { n: 'cursor:ns-resize;top:0;left:6px;right:6px;height:4px', s: 'cursor:ns-resize;bottom:0;left:6px;right:6px;height:4px',
        w: 'cursor:ew-resize;left:0;top:6px;bottom:6px;width:4px', e: 'cursor:ew-resize;right:0;top:6px;bottom:6px;width:4px',
        nw: 'cursor:nwse-resize;top:0;left:0;width:8px;height:8px', ne: 'cursor:nesw-resize;top:0;right:0;width:8px;height:8px',
        sw: 'cursor:nesw-resize;bottom:0;left:0;width:8px;height:8px', se: 'cursor:nwse-resize;bottom:0;right:0;width:8px;height:8px' };
      for (const [d, s2] of Object.entries(dirs)) {
        const el = document.createElement('div');
        el.style.cssText = `position:fixed;z-index:2147483647;${s2}`;
        el.addEventListener('mousedown', (e) => { if (e.button === 0) { e.preventDefault(); send('resize:' + d); } });
        host.appendChild(el);
      }
    }
  };
  if (document.documentElement && document.head) mount();
  document.addEventListener('DOMContentLoaded', mount);
})();
