(() => {
  if (window.top !== window || window.__lpPage) return;
  window.__lpPage = true;
  const MAC = __LP_MAC__;
  const send = (m) => window.ipc.postMessage(m);

  window.__lpConfirmUpdate = (cx) => {
    if (document.getElementById('lp-update-confirm')) return;
    const host = document.createElement('div');
    host.id = 'lp-update-confirm';
    const sb = Math.max(0, window.innerWidth - document.documentElement.clientWidth);
    const right = Math.max(10, cx - sb - 130);
    const arrow = Math.min(236, Math.max(14, cx - sb - right - 5));
    host.style.cssText = `position:fixed;top:14px;right:${right}px;z-index:2147483647`;
    const root = host.attachShadow({ mode: 'open' });
    root.innerHTML = `<style>
      .tip{position:relative;width:260px;box-sizing:border-box;padding:14px;border-radius:12px;background:rgb(16,16,20);color:#f4f4f6;
        border:1px solid rgba(255,255,255,.1);box-shadow:0 14px 40px rgba(0,0,0,.55);font:13px/1.45 system-ui,-apple-system,"Segoe UI",sans-serif;
        animation:in .18s cubic-bezier(.2,.8,.2,1)}
      .tip:before{content:"";position:absolute;top:-6px;right:${arrow}px;width:10px;height:10px;transform:rotate(45deg);background:rgb(16,16,20);
        border-left:1px solid rgba(255,255,255,.1);border-top:1px solid rgba(255,255,255,.1)}
      b{display:block;font-size:13.5px;margin-bottom:4px}
      p{margin:0 0 12px;color:rgba(244,244,246,.62)}
      .row{display:flex;gap:8px;justify-content:flex-end}
      button{all:unset;box-sizing:border-box;height:30px;padding:0 12px;border-radius:8px;font-weight:600;font-size:12.5px;cursor:pointer;
        display:inline-flex;align-items:center;transition:background .12s}
      .no{background:rgba(255,255,255,.07);color:#f4f4f6}.no:hover{background:rgba(255,255,255,.12)}
      .go{background:#f0f0f4;color:#0b0b0f}.go:hover{background:#fff}
      button:focus-visible{outline:2px solid rgba(255,255,255,.5);outline-offset:1px}
      @keyframes in{from{opacity:0;transform:translateY(-6px) scale(.97)}to{opacity:1;transform:none}}
    </style><div class="tip" role="alertdialog" aria-label="Unsaved changes"><b>Unsaved changes</b>
      <p>You have changes that are not saved yet. Updating restarts the app and they will be lost.</p>
      <div class="row"><button class="no">Not now</button><button class="go">Update anyway</button></div></div>`;
    const close = () => { host.remove(); document.removeEventListener('keydown', esc, true); document.removeEventListener('mousedown', out, true); };
    const esc = (e) => { if (e.key === 'Escape') close(); };
    const out = (e) => { if (!host.contains(e.target)) close(); };
    root.querySelector('.no').addEventListener('click', close);
    root.querySelector('.go').addEventListener('click', () => { close(); send('update-go'); });
    document.addEventListener('keydown', esc, true);
    document.addEventListener('mousedown', out, true);
    (document.body || document.documentElement).appendChild(host);
    root.querySelector('.go').focus();
  };
  try { Object.defineProperty(window, 'luaprotectApp', { value: Object.freeze({ version: '__LP_VER__', platform: MAC ? 'macos' : (/Win/.test(navigator.platform) ? 'windows' : 'linux') }) }); } catch (_) {}

  // The site's skip link would peek out at the top edge.
  const css = document.createElement('style');
  css.textContent = '.skip-to-content:not(:focus){transform:translateY(-200%)!important}';
  const addCss = () => { if (!css.isConnected) (document.head || document.documentElement).appendChild(css); };
  if (document.documentElement) addCss();
  document.addEventListener('DOMContentLoaded', addCss);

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
})();
