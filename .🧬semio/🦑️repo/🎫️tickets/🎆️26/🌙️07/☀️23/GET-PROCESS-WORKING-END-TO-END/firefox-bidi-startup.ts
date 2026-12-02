/** 🦊️ Connects to a live Firefox with bounded startup and per-socket timeouts. */
export async function connectFirefoxBiDi(url: string, options: { alive: () => boolean; timeoutMs?: number; attemptTimeoutMs?: number; retryMs?: number; socket?: (url: string) => WebSocket }): Promise<WebSocket> {
  const { alive, timeoutMs = 120000, attemptTimeoutMs = 2000, retryMs = 500, socket = (address) => new WebSocket(address) } = options;
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (!alive()) throw new Error("[FAIL] firefox exited before bidi became reachable");
    const ws = socket(url);
    try {
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => finish(false), Math.min(attemptTimeoutMs, Math.max(1, deadline - Date.now())));
        const finish = (opened: boolean) => {
          clearTimeout(timer);
          ws.onopen = ws.onerror = ws.onclose = null;
          if (opened) resolve(); else reject(new Error("bidi socket not open"));
        };
        ws.onopen = () => finish(true);
        ws.onerror = ws.onclose = () => finish(false);
      });
      return ws;
    } catch {
      try { ws.close(); } catch {}
      if (!alive()) throw new Error("[FAIL] firefox exited before bidi became reachable");
      const remaining = deadline - Date.now();
      if (remaining > 0) await new Promise((resolve) => setTimeout(resolve, Math.min(retryMs, remaining)));
    }
  }
  throw new Error("[DEBUG] firefox bidi unreachable");
}
