/** 🩹️ Serves a stand-in for a module no origin has published yet, only while its file is absent, and adds missing exports. Loaded into Vite by `local-hook.py`. */
import { existsSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { withMissingExports } from "./missing-exports.mjs";
import { snapshotPin } from "./pin-snapshot.mjs";

const standIns = [
  ["/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🟦️.ts", "./route.ts"],
  ["/🔨️modules/🔲️pixels/🖊️pressure/🟦️.ts", "./pressure.ts"],
].map(([missing, file]) => [missing, fileURLToPath(new URL(file, import.meta.url))]);

export function mediaRouteStandIn(snapshot) {
  const served = new Set();
  const plugin = {
    name: "semio-local:stand-in",
    enforce: "pre",
    resolveId(source, importer) {
      if (!importer || !source.endsWith("/🟦️.ts") || !source.startsWith(".")) return null;
      const wanted = resolve(dirname(importer.split("?")[0]), source);
      const standIn = standIns.find(([missing]) => wanted.endsWith(missing));
      if (!standIn || existsSync(wanted)) return null;
      if (!served.has(wanted)) console.warn(`[stand-in] serving ${standIn[1]} for the missing ${wanted}`);
      served.add(wanted);
      return standIn[1];
    },
    transform(code, id) {
      const patched = withMissingExports(id, code);
      if (!patched) return null;
      if (!served.has(id)) console.warn(`[stand-in] adding ${patched.added.join(", ")} to ${id}`);
      served.add(id);
      return { code: patched.code, map: null };
    },
  };
  return snapshot ? [snapshotPin(snapshot), plugin] : [plugin];
}
