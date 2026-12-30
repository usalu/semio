import type {IncomingMessage, Server} from "node:http";

/** 🔎️ Observes origin requests including those initiated by a service worker. */
export function observeEnergyRequests(server: Server) {
  const paths: string[] = [];
  const request = (message: IncomingMessage) => {
    try {
      const path = decodeURIComponent(new URL(message.url ?? "/", "http://127.0.0.1").pathname);
      if (path.includes("/🔋️energy/") && path.endsWith(".core.wasm.gz.bin")) paths.push(path);
    } catch {}
  };
  server.on("request", request);
  return {paths, close: () => server.off("request", request)};
}
