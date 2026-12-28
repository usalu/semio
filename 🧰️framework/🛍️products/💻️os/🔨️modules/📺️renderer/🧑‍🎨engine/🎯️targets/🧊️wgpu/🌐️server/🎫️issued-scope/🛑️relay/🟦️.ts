import type { IncomingMessage, ServerResponse } from "node:http";
import { SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 } from "../../../../../../../🔌️plugin/📇️registry/🌎️hub-source/🛰️scoped-proxy/🟦️.ts";

const origin = "http://127.0.0.1";

/** 🚫️ Refuses direct module discovery through the generic Hub relay when a scope owns the browser. */
export function deniesUnscopedWgpuModuleRouteV1(path: string): boolean {
  try {
    if (!path.startsWith("/") || path.startsWith("//")) return true;
    const incoming = new URL(path, origin);
    const decoded = new URL(decodeURIComponent(incoming.pathname), origin);
    if (incoming.origin !== origin || decoded.origin !== origin) return true;
    return decoded.pathname === SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 || decoded.pathname.startsWith(SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 + "/");
  } catch {
    return true;
  }
}

/** 🧱️ Keeps the generic local relay from providing an escape route around issued module scope. */
export function blockUnscopedWgpuModuleRelayV1() {
  return {
    name: "semio-wgpu-scoped-module-relay",
    enforce: "pre" as const,
    configureServer(server: { middlewares: { use(handler: (request: IncomingMessage, response: ServerResponse, next: () => void) => void): void } }) {
      server.middlewares.use((request, response, next) => {
        if (!deniesUnscopedWgpuModuleRouteV1(request.url ?? "")) return next();
        response.writeHead(404, { "cache-control": "no-store" });
        response.end();
      });
    },
  };
}
