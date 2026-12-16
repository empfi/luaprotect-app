(() => {
  if (window.top !== window || window.__lpTopbar) return;
  window.__lpTopbar = true;
  const MAC = __LP_MAC__;
  const SPLIT = __LP_SPLIT__;
  if (!SPLIT) { try { Object.defineProperty(window, 'luaprotectApp', { value: Object.freeze({ version: '__LP_VER__', platform: 'linux' }) }); } catch (_) {} }
  const H = 40;
  const HOME = __LP_HOME__;
  const UPDATED = __LP_UPDATED__;
  const send = (m) => window.ipc.postMessage(m);

  const css = `
    :host{all:initial}
    .bar{position:fixed;inset:0 0 auto 0;height:${H}px;display:flex;align-items:stretch;
      background:#0b0b0f;border-bottom:1px solid rgba(255,255,255,.07);color:#f4f4f6;
      font:500 12.5px/1 -apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;
      user-select:none;-webkit-user-select:none;z-index:2147483647;padding-left:${MAC ? 78 : 12}px}
    .brand{display:flex;align-items:center;gap:8px;margin-right:8px;letter-spacing:-.01em;pointer-events:none;font-weight:600}
    .brand svg{width:15px;height:18px;stroke:none}
    .drag{flex:1;min-width:24px}
    button{all:unset;box-sizing:border-box;width:28px;height:26px;display:grid;place-items:center;border-radius:6px;flex:none;
      color:rgba(255,255,255,.55);cursor:default;transition:background .12s,color .12s}
    button:hover{background:rgba(255,255,255,.08);color:#fff}
    button:active{background:rgba(255,255,255,.14)}
    button:focus-visible{outline:2px solid var(--a);outline-offset:-2px}
    svg{width:14px;height:14px;fill:none;stroke:currentColor;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}
    .upd{width:auto;height:24px;margin:8px 8px 8px 0;padding:0 11px;border-radius:12px;color:#fff;font-weight:600;font-size:11.5px;
      background:linear-gradient(180deg,#3b82f6,#2563eb);cursor:pointer;animation:upd-in .4s cubic-bezier(.2,.8,.2,1)}
    .upd:hover{background:linear-gradient(180deg,#60a5fa,#2563eb);color:#fff}
    .upd[hidden]{display:none}
    @keyframes upd-in{from{opacity:0;transform:translateY(-6px)}to{opacity:1;transform:none}}
    .win{display:flex}
    .ov{position:fixed;inset:0;z-index:2147483647;display:grid;place-items:center;overflow:hidden;background:#050508;animation:ov-in .35s ease both}
    .ov.out{animation:ov-out .6s ease forwards}
    .ov .glow{position:absolute;width:140vmax;height:140vmax;left:50%;top:50%;margin:-70vmax 0 0 -70vmax;
      background:radial-gradient(circle,rgba(59,130,246,.34) 0%,rgba(37,99,235,.14) 18%,transparent 42%);
      transform:scale(.2);animation:ov-glow 2.4s cubic-bezier(.2,.8,.2,1) .1s forwards}
    .ov .stage{position:relative;width:220px;height:220px;display:grid;place-items:center}
    .ov .ring{position:absolute;inset:0;border-radius:50%;border:1.5px solid rgba(96,165,250,.55);opacity:0;animation:ov-ring 2.2s cubic-bezier(.15,.7,.2,1) forwards;animation-delay:calc(.35s + var(--d)*.28s)}
    .ov .sweep{position:absolute;inset:18px;border-radius:50%;
      background:conic-gradient(from 0deg,transparent 0 55%,rgba(147,197,253,.95) 100%);
      -webkit-mask:radial-gradient(circle,transparent 62%,#000 63%,#000 66%,transparent 67%);mask:radial-gradient(circle,transparent 62%,#000 63%,#000 66%,transparent 67%);
      opacity:0;animation:ov-sweep 1.5s cubic-bezier(.4,0,.2,1) .25s forwards}
    .ov .logo{stroke:none;width:78px;height:93px;opacity:0;filter:blur(14px);transform:scale(.55) rotate(-8deg);animation:ov-logo .9s cubic-bezier(.2,1.1,.3,1) .45s forwards}
    .ov .dot{position:absolute;left:50%;top:50%;width:4px;height:4px;margin:-2px;border-radius:50%;background:#93c5fd;opacity:0;
      animation:ov-dot 1.5s cubic-bezier(.1,.7,.2,1) forwards;animation-delay:calc(.7s + var(--i)*.02s)}
    .ov .txt{position:absolute;left:0;right:0;top:calc(50% + 150px);text-align:center;opacity:0;animation:ov-txt .8s cubic-bezier(.2,.8,.2,1) 1.25s forwards}
    .ov .txt b{display:block;font-size:20px;font-weight:650;letter-spacing:-.01em;color:#f4f4f6}
    .ov .txt span{display:block;margin-top:8px;font-size:12.5px;color:rgba(244,244,246,.55);letter-spacing:.14em;text-transform:uppercase}
    .ov .tick{display:inline-block;width:14px;height:14px;margin:-2px 8px 0 0;vertical-align:middle}
    .ov .tick path{fill:none;stroke:#60a5fa;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:20;stroke-dashoffset:20;animation:ov-tick .5s ease 1.7s forwards}
    @keyframes ov-in{from{opacity:0}to{opacity:1}}
    @keyframes ov-out{to{opacity:0;transform:scale(1.04)}}
    @keyframes ov-glow{to{transform:scale(1)}}
    @keyframes ov-ring{0%{opacity:.9;transform:scale(.25)}100%{opacity:0;transform:scale(3.4)}}
    @keyframes ov-sweep{0%{opacity:0;transform:rotate(-120deg) scale(.7)}25%{opacity:1}100%{opacity:0;transform:rotate(420deg) scale(1.15)}}
    @keyframes ov-logo{to{opacity:1;filter:blur(0);transform:none}}
    @keyframes ov-dot{0%{opacity:0;transform:translate(0,0) scale(.4)}15%{opacity:1}100%{opacity:0;transform:translate(var(--x),var(--y)) scale(1)}}
    @keyframes ov-txt{from{opacity:0;transform:translateY(10px);filter:blur(6px)}to{opacity:1;transform:none;filter:blur(0)}}
    @keyframes ov-tick{to{stroke-dashoffset:0}}
    @media (prefers-reduced-motion:reduce){.ov *{animation-duration:.01s!important;animation-delay:0s!important}}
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
      send(b.dataset.a);
    });
    if (UPDATED) {
      const dots = Array.from({ length: 28 }, (_, i) => {
        const a = (i / 28) * Math.PI * 2 + (i % 2) * 0.12, r = 120 + (i % 5) * 38;
        return `<i class="dot" style="--i:${i};--x:${Math.round(Math.cos(a) * r)}px;--y:${Math.round(Math.sin(a) * r)}px"></i>`;
      }).join('');
      const ov = document.createElement('div');
      ov.className = 'ov';
      ov.innerHTML = `<div class="glow"></div><div class="stage"><i class="ring" style="--d:0"></i><i class="ring" style="--d:1"></i><i class="ring" style="--d:2"></i><div class="sweep"></div>${mark('logo')}${dots}<div class="txt"><b>LuaProtect is up to date</b><span><svg class="tick" viewBox="0 0 16 16"><path d="M3 8.5l3.2 3.2L13 4.8"/></svg>Version ${UPDATED}</span></div></div>`;
      root.appendChild(ov);
      setTimeout(() => ov.classList.add('out'), 3300);
      setTimeout(() => { ov.remove(); send('updated-done'); }, 3900);
    }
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
