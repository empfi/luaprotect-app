(() => {
  if (window.top !== window || window.__lpTopbar) return;
  window.__lpTopbar = true;
  const MAC = __LP_MAC__;
  const SPLIT = __LP_SPLIT__; // own webview above the page (Windows/macOS) instead of injected into it
  const H = 40;
  const HOME = __LP_HOME__;
  const send = (m) => window.ipc.postMessage(m);
  let authState = false, searchEl = null;
  window.__lpAuth = (a) => { authState = !!a; if (searchEl) searchEl.hidden = !authState; };

  const css = `
    :host{all:initial}
    .bar{position:fixed;inset:0 0 auto 0;height:${H}px;display:flex;align-items:stretch;
      background:#0b0b0f;border-bottom:1px solid rgba(255,255,255,.07);color:#f4f4f6;
      font:500 12.5px/1 -apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;
      user-select:none;-webkit-user-select:none;z-index:2147483647;padding-left:${MAC ? 78 : 12}px}
    .brand{display:flex;align-items:center;gap:8px;margin-right:8px;letter-spacing:-.01em;pointer-events:none;font-weight:600}
    .brand svg{width:15px;height:18px;stroke:none}
    .drag{flex:1;min-width:24px}
    .search span{flex:1;text-align:left}
    .search kbd{font:inherit;font-size:10.5px;opacity:.6}
    button{all:unset;box-sizing:border-box;width:28px;height:26px;display:grid;place-items:center;border-radius:6px;flex:none;
      color:rgba(255,255,255,.55);cursor:default;transition:background .12s,color .12s}
    button:hover{background:rgba(255,255,255,.08);color:#fff}
    button:active{background:rgba(255,255,255,.14)}
    button:focus-visible,.search:focus-visible{outline:2px solid var(--a);outline-offset:-2px}
    .search[hidden]{display:none}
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
      <div class="drag" id="drag"></div>
      <button class="search" id="search" hidden>${ic('<circle cx="7" cy="7" r="4"/><path d="m10 10 3 3"/>')}<span>Search</span><kbd>${MAC ? '&#8984; K' : 'Ctrl K'}</kbd></button>
      ${MAC ? '' : `<div class="win">
        <button data-a="min" title="Minimize">${ic('<path d="M3 8h10"/>')}</button>
        <button data-a="max" title="Maximize">${ic('<rect x="3" y="3" width="10" height="10" rx="1"/>')}</button>
        <button data-a="close" class="close" title="Close">${ic('<path d="m3.5 3.5 9 9m0-9-9 9"/>')}</button>
      </div>`}
    </div>`;

  const paletteKey = () => {
    if (SPLIT) return send('search');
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
    else if (e.altKey && !mod && e.key === 'ArrowLeft') f = () => send('back');
    else if (e.altKey && !mod && e.key === 'ArrowRight') f = () => send('forward');
    else if (e.key === 'F11') f = () => send('fullscreen');
    if (f) { e.preventDefault(); e.stopPropagation(); f(); }
  }, true);

  const mount = () => {
    if (document.getElementById('lp-topbar')) return;
    const host = document.createElement('div');
    host.id = 'lp-topbar';
    const root = host.attachShadow({ mode: 'open' });
    root.innerHTML = `<style>${css}</style>${html}`;
    document.documentElement.appendChild(host);

    if (SPLIT) {
      const st = document.createElement('style');
      st.textContent = 'html,body{margin:0;height:100%;overflow:hidden;background:#0b0b0f}';
      document.head.appendChild(st);
    }

    // The page lives in a fixed box below the bar so its own fixed headers and sidebars
    // line up under it instead of sliding behind it.
    const s = document.createElement('style');
    if (!SPLIT) s.textContent = `html{overflow:hidden!important;scrollbar-gutter:auto!important;background:#09090b}
      html body:not(#lp-x){overflow-x:hidden!important;overflow-y:auto!important}
      body{position:fixed!important;top:${H}px!important;left:0!important;right:0!important;bottom:0!important;width:auto!important;height:auto!important;min-width:0!important;max-width:none!important;min-height:0!important;max-height:none!important;margin:0!important;overflow:auto!important;transform:translateZ(0)}`;
    if (!SPLIT) document.head.appendChild(s);


    const bar = root.getElementById('bar');
    bar.addEventListener('click', (e) => {
      const b = e.target.closest('button');
      if (!b) return;
      if (b.id === 'search') paletteKey();
      else send(b.dataset.a);
    });
    // The search pill only makes sense inside the dashboard, so it waits for a signed-in user.
    const searchBtn = root.getElementById('search');
    searchEl = searchBtn;
    searchBtn.hidden = !authState;
    if (!SPLIT) {
      const authed = () => { try { return !!localStorage.getItem('luaprotect_user'); } catch (_) { return false; } };
      const syncSearch = () => { searchBtn.hidden = !authed() || /^\/(login|register|forgot|reset)/.test(location.pathname); };
      syncSearch();
      setInterval(syncSearch, 1000);
    }
    const drag = root.getElementById('drag');
    bar.addEventListener('mousedown', (e) => { if (e.button === 0 && (e.target === drag || e.target === bar || e.target.classList.contains('brand'))) send('drag'); });
    bar.addEventListener('dblclick', (e) => { if (e.target === drag || e.target === bar) send('max'); });

    if (!MAC && !SPLIT) {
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
