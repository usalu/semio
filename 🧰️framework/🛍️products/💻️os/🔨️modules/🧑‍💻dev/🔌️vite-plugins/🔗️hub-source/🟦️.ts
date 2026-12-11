import schema from "./🔣️.json" with { type: "json" };
import { MODULE_PLUGIN_ROUTE, moduleRoutePath } from "../../../🔌️plugin/📇️registry/📦️deployment/📋️data/🟦️.ts";

export const DEV_MODULE_SOURCE_ENV_V1 = "SEMIO_DEV_MODULE_SOURCE";

/** 🔗️ Selects an external Hub as the only local development source for the selected app. */
export function linkedHubModuleRouteV1(source: string | undefined, command: "build" | "serve", hub: string | undefined, localOnly: string | undefined, directory: string): string | undefined {
  if (source === undefined) return undefined;
  if (source !== schema.properties.source.const || command !== "serve" || (localOnly !== undefined && localOnly !== "0" && localOnly !== "false")) throw Error("External Hub module source requires a linked development serve");
  let url: URL;
  try { url = new URL(hub ?? ""); } catch { throw Error("External Hub module source requires a valid Hub URL"); }
  if (!["http:", "https:"].includes(url.protocol) || !url.hostname || url.username || url.password || url.hash) throw Error("External Hub module source requires a valid Hub URL");
  return `${MODULE_PLUGIN_ROUTE}/${directory}`;
}

/** 🛡️ Refuses local app modules while preserving every other development route. */
export function linkedHubModuleGuardV1(route: string) {
  return { name: "semio-linked-hub-module-guard", enforce: "pre" as const, configureServer(server: { middlewares: { use(handler: (request: { url?: string }, response: { statusCode: number; setHeader(name: string, value: string): void; end(): void }, next: () => void) => void): void } }) {
    server.middlewares.use((request, response, next) => {
      const path = moduleRoutePath(request.url ?? "");
      if (path === route || path?.startsWith(`${route}/`)) { response.statusCode = 404; response.setHeader("x-semio-dev-module-source", "external-hub"); response.end(); return; }
      next();
    });
  } };
}
