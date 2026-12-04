(moduleUrl, folderUri) => {
  window.__reconnectFixture = {moduleUrl, folderUri};
  const NativeSocket = window.WebSocket;
  window.__reconnectSockets = [];
  window.WebSocket = new Proxy(NativeSocket, {construct(target, args) {
    const socket = new target(...args);
    if (new URL(String(args[0]), location.href).pathname === "/semio-stream-mux") window.__reconnectSockets.push(socket);
    return socket;
  }});
}
