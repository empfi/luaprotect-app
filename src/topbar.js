(() => {
  if (window.top !== window || window.__lpTopbar) return;
  window.__lpTopbar = true;
  const MAC = __LP_MAC__;
  const SPLIT = __LP_SPLIT__;
  if (!SPLIT) { try { Object.defineProperty(window, 'luaprotectApp', { value: Object.freeze({ version: '__LP_VER__', platform: 'linux' }) }); } catch (_) {} }
  const H = 40;
  const HOME = __LP_HOME__;
  const UPDATED = __LP_UPDATED__;
  const NOTES = __LP_NOTES__;
  const send = (m) => window.ipc.postMessage(m);

  const css = `
    :host{all:initial}
    .bar{position:fixed;inset:0 0 auto 0;height:${H}px;display:flex;align-items:stretch;
      background:#0b0b0f;border-bottom:1px solid rgba(255,255,255,.07);color:#f4f4f6;
      font:500 12.5px/1 -apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;
      user-select:none;-webkit-user-select:none;z-index:1;padding-left:${MAC ? 78 : 12}px}
    .brand{display:flex;align-items:center;gap:8px;margin-right:8px;letter-spacing:-.01em;pointer-events:none;font-weight:600}
    .brand svg{width:15px;height:18px;stroke:none}
    .drag{flex:1;min-width:24px}
    button{all:unset;box-sizing:border-box;width:28px;height:26px;display:grid;place-items:center;border-radius:6px;flex:none;
      color:rgba(255,255,255,.55);cursor:default;transition:background .12s,color .12s}
    button:hover{background:rgba(255,255,255,.08);color:#fff}
    button:active{background:rgba(255,255,255,.14)}
    button:focus-visible{outline:2px solid var(--a);outline-offset:-2px}
    svg{width:14px;height:14px;fill:none;stroke:currentColor;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}
    #sync{align-self:center;cursor:pointer;margin-right:8px;position:relative}
    #sync[hidden]{display:none}
    #sync[data-state=active]:after,#sync[data-state=attention]:after{content:"";position:absolute;top:3px;right:3px;width:6px;height:6px;border-radius:50%;background:#34d399;box-shadow:0 0 0 2px #0b0b0f}
    #sync[data-state=attention]:after{background:#fbbf24}
    .upd{width:auto;height:24px;margin:8px 8px 8px 0;padding:0 11px;border-radius:12px;color:#fff;font-weight:600;font-size:11.5px;
      background:linear-gradient(180deg,#3b82f6,#2563eb);cursor:pointer;animation:upd-in .4s cubic-bezier(.2,.8,.2,1)}
    .upd:hover{background:linear-gradient(180deg,#60a5fa,#2563eb);color:#fff}
    .upd[hidden]{display:none}
    @keyframes upd-in{from{opacity:0;transform:translateY(-6px)}to{opacity:1;transform:none}}
    .win{display:flex}
    .ov{position:fixed;inset:0;z-index:10;display:grid;place-items:center;overflow:hidden;background:#09090b;color:#f4f4f6;
      font:500 13px/1.4 Inter,-apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;animation:ov-in .3s ease both}
    .ov:before{content:"";position:absolute;inset:0;opacity:0;animation:ov-in 1.2s ease .1s forwards;
      background-image:radial-gradient(rgba(244,244,246,.11) 1px,transparent 1.3px);background-size:24px 24px;
      -webkit-mask-image:radial-gradient(circle at 50% 44%,#000 0,transparent 58%);mask-image:radial-gradient(circle at 50% 44%,#000 0,transparent 58%)}
    .ov.out{animation:ov-out .5s cubic-bezier(.4,0,.2,1) forwards}
    .ov .col{position:relative;display:flex;flex-direction:column;align-items:center;width:min(438px,calc(100vw - 48px));max-height:calc(100vh - 60px)}
    .ov .col>*{flex-shrink:0}
    .ov .logo{width:78px;height:93px;overflow:visible;stroke:none;fill:none;animation:ov-settle .9s cubic-bezier(.3,0,.2,1) 1s both}
    .ov .p1,.ov .p2,.ov .p3{opacity:0;animation:ov-piece .9s cubic-bezier(.16,1.1,.3,1) forwards}
    .ov .p1{--x:0px;--y:-46px;animation-delay:.1s}
    .ov .p3{--x:46px;--y:0px;animation-delay:.28s}
    .ov .p2{--x:0px;--y:46px;animation-delay:.46s}
    .ov .sheen{transform:translateX(-150px) skewX(-18deg);animation:ov-sheen .95s cubic-bezier(.4,0,.2,1) 1.05s forwards}
    .ov h1{margin:20px 0 0;font-size:26px;font-weight:650;letter-spacing:-.025em;opacity:0;animation:ov-up .6s cubic-bezier(.2,.8,.2,1) .95s forwards}
    .ov h1 b{font-weight:650;background:linear-gradient(180deg,#bfdbfe,#3b82f6);-webkit-background-clip:text;background-clip:text;color:transparent}
    .ov .notes{box-sizing:border-box;width:100%;margin-top:24px;padding:20px 22px;flex-shrink:1;overflow:auto;min-height:0;
      border-radius:16px;border:1px solid rgba(255,255,255,.09);background:rgba(21,21,26,.97);box-shadow:0 12px 40px #0003;
      animation:ov-up .5s cubic-bezier(.2,.8,.2,1) 1.05s both}
    .ov h2{margin:0 0 12px;font-size:14px;letter-spacing:-.01em;font-weight:600}
    .ov ul{margin:0;padding:0;list-style:none}
    .ov li{display:flex;gap:12px;align-items:flex-start;color:#c5c6cf;font-size:13px;font-weight:400;line-height:1.55;overflow-wrap:anywhere;user-select:text}
    .ov li+li{margin-top:12px}
    .ov li:before{content:"";flex:none;width:6px;height:6px;border-radius:50%;background:#60a5fa;margin-top:7px;box-shadow:0 0 0 4px #3b82f614}
    .ov .continue{margin-top:20px;width:100%;height:38px;cursor:pointer;background:#f4f4f6;color:#111116;font:600 13px system-ui;
      border-radius:10px;animation:ov-up .45s ease 1.15s both}
    .ov .continue:hover{background:#fff}
    .ov .continue:focus-visible{outline:2px solid #60a5fa;outline-offset:3px}
    .ov .continue:active{background:#dfe3ef}
    @keyframes ov-in{from{opacity:0}to{opacity:1}}
    @keyframes ov-out{to{opacity:0;transform:scale(1.03)}}
    @keyframes ov-piece{from{opacity:0;transform:translate(var(--x),var(--y)) scale(.92)}to{opacity:1;transform:none}}
    @keyframes ov-settle{0%{transform:scale(1)}45%{transform:scale(1.05)}100%{transform:scale(1)}}
    @keyframes ov-sheen{to{transform:translateX(230px) skewX(-18deg)}}
    @keyframes ov-up{from{opacity:0;transform:translateY(10px)}to{opacity:1;transform:none}}
    @media (prefers-reduced-motion:reduce){.ov *,.ov:before{animation-duration:.01s!important;animation-delay:0s!important}}
    .win button{width:46px;height:100%;border-radius:0}
    .win .close:hover{background:#e5484d;color:#fff}
    .host{--a:#ef3b2d}
  `;
  const ic = (d, w) => `<svg viewBox="0 0 16 16"${w ? ` style="width:${w}px;height:${w}px"` : ''}>${d}</svg>`;
  const mark = (cls) => `<svg class="${cls}" viewBox="0 0 84 100"><defs><linearGradient id="md" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#60a5fa"/><stop offset="1" stop-color="#1d4ed8"/></linearGradient><linearGradient id="ml" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#bfdbfe"/><stop offset="1" stop-color="#3b82f6"/></linearGradient></defs><g fill="url(#md)"><rect width="30" height="100" rx="7"/><rect x="38" y="70" width="30" height="30" rx="7"/></g><path fill="url(#ml)" d="M38 0H54A30 30 0 0 1 54 60H38Z"/></svg>`;
  const html = `
    <div class="bar host" id="bar">
      <div class="brand">${mark('')}LuaProtect</div>
      <div class="drag" id="drag"></div>
      <button hidden id="sync" data-a="open-sync" title="Local Sync">${ic('<path d="M2 7a6 6 0 0 1 10-3l2 2M14 2v4h-4M14 9a6 6 0 0 1-10 3l-2-2M2 14v-4h4"/>')}</button>
      <button class="upd" id="upd" data-a="update" hidden title="Install the update and restart"></button>
      ${MAC ? '' : `<div class="win">
        <button data-a="min" title="Minimize">${ic('<path d="M3 8h10"/>')}</button>
        <button data-a="max" title="Maximize">${ic('<rect x="3" y="3" width="10" height="10" rx="1"/>')}</button>
        <button data-a="close" class="close" title="Close">${ic('<path d="m3.5 3.5 9 9m0-9-9 9"/>')}</button>
      </div>`}
    </div>`;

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

    // Linux: keep the page in a fixed box below the bar.
    const s = document.createElement('style');
    if (!SPLIT) s.textContent = `html{overflow:hidden!important;scrollbar-gutter:auto!important;background:#09090b}
      html body:not(#lp-x){overflow-x:hidden!important;overflow-y:auto!important}
      body{position:fixed!important;top:${H}px!important;left:0!important;right:0!important;bottom:0!important;width:auto!important;height:auto!important;min-width:0!important;max-width:none!important;min-height:0!important;max-height:none!important;margin:0!important;overflow:auto!important;transform:translateZ(0)}`;
    if (!SPLIT) document.head.appendChild(s);


    const bar = root.getElementById('bar');
    bar.addEventListener('click', (e) => {
      const b = e.target.closest('button');
      if (!b) return;
      if (b.id === 'upd') { const r = b.getBoundingClientRect(); send('update:' + Math.max(0, Math.round(window.innerWidth - (r.left + r.width / 2)))); return; }
      send(b.dataset.a);
    });
    if (UPDATED && (SPLIT || sessionStorage.getItem('lp-whats-new') !== UPDATED)) {
      if (!SPLIT) sessionStorage.setItem('lp-whats-new', UPDATED);
      const ov = document.createElement('div');
      ov.className = 'ov';
      ov.innerHTML = `<div class="col"><svg class="logo" viewBox="0 0 84 100"><defs><linearGradient id="od" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#60a5fa"/><stop offset="1" stop-color="#1d4ed8"/></linearGradient><linearGradient id="ol" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="84" y2="100"><stop offset="0" stop-color="#bfdbfe"/><stop offset="1" stop-color="#3b82f6"/></linearGradient><linearGradient id="os" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".5" stop-color="#fff" stop-opacity=".55"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient><clipPath id="oc"><rect width="30" height="100" rx="7"/><rect x="38" y="70" width="30" height="30" rx="7"/><path d="M38 0H54A30 30 0 0 1 54 60H38Z"/></clipPath></defs><rect class="p1" width="30" height="100" rx="7" fill="url(#od)"/><rect class="p2" x="38" y="70" width="30" height="30" rx="7" fill="url(#od)"/><path class="p3" fill="url(#ol)" d="M38 0H54A30 30 0 0 1 54 60H38Z"/><g clip-path="url(#oc)"><rect class="sheen" x="-30" y="-10" width="46" height="120" fill="url(#os)"/></g></svg><h1>Updated to <b>${UPDATED}</b></h1><div class="notes"><h2 id="notes-title">What&rsquo;s new</h2><ul></ul></div><button class="continue" type="button">Continue to LuaProtect</button></div>`;
      ov.setAttribute('role', 'dialog');
      ov.setAttribute('aria-modal', 'true');
      ov.setAttribute('aria-labelledby', 'notes-title');
      for (const note of NOTES) {
        const li = document.createElement('li');
        li.textContent = note;
        ov.querySelector('ul').appendChild(li);
      }
      root.appendChild(ov);
      const done = ov.querySelector('.continue');
      const dismiss = () => {
        if (done.disabled) return;
        done.disabled = true;
        window.removeEventListener('keydown', onKey, true);
        ov.classList.add('out');
        setTimeout(() => { ov.remove(); send('updated-done'); }, matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 500);
      };
      const onKey = e => {
        if (e.key === 'Escape' || e.key === 'Enter') { e.preventDefault(); dismiss(); }
        if (e.key === 'Tab') { e.preventDefault(); done.focus(); }
      };
      window.addEventListener('keydown', onKey, true);
      done.addEventListener('click', dismiss);
      done.focus({ preventScroll: true });
    }
    const sync = root.getElementById('sync');
    window.__lpSyncStatus = state => {
      sync.hidden = state === 'hide';
      sync.dataset.state = state;
      sync.title = state === 'attention' ? 'Local Sync needs attention' : 'Local Sync';
    };
    const upd = root.getElementById('upd');
    window.__lpUpdate = (v) => { upd.textContent = 'Restart to update to v' + v; upd.hidden = false; };
    if (window.__lpUpd) window.__lpUpdate(window.__lpUpd);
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
