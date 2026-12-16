(() => {
  if (window.top !== window || window.__lpPage) return;
  window.__lpPage = true;
  const MAC = __LP_MAC__;
  const send = (m) => window.ipc.postMessage(m);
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
