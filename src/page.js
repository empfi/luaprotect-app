(() => {
  if (window.top !== window || window.__lpPage) return;
  window.__lpPage = true;
  const MAC = __LP_MAC__;
  const send = (m) => window.ipc.postMessage(m);

  // The site's skip link is parked just above the page; in this window its edge can peek
  // out at the top, so keep it fully hidden until it is focused.
  const css = document.createElement('style');
  css.textContent = '.skip-to-content:not(:focus){transform:translateY(-200%)!important}';
  const addCss = () => { if (!css.isConnected) (document.head || document.documentElement).appendChild(css); };
  if (document.documentElement) addCss();
  document.addEventListener('DOMContentLoaded', addCss);

  // Shortcuts (Cmd on macOS, Ctrl elsewhere).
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

  // Tell the topbar whether a user is signed in (it shows the search pill only then).
  let last = null;
  const report = () => {
    let a = false;
    try { a = !!localStorage.getItem('luaprotect_user'); } catch (_) {}
    a = a && !/^\/(login|register|forgot|reset)/.test(location.pathname);
    if (a !== last) { last = a; send('auth:' + (a ? 1 : 0)); }
  };
  report();
  setInterval(report, 1000);
})();
