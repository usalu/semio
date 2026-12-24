/** 📌️ A source snapshot reaches the live tree through the workspace package links of its installed dependencies. This answers
 * the snapshot's own copy of such a file, so a server rooted in the snapshot reads no live source. */
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = fileURLToPath(new URL(".", import.meta.url));
export const liveRoot = here.slice(0, here.indexOf("/.🧬semio/"));

export function pinnedPath(snapshot, importer, resolved) {
  if (!snapshot || !importer?.startsWith(snapshot + "/") || !resolved.startsWith(liveRoot + "/")) return null;
  const rest = resolved.slice(liveRoot.length);
  if (rest.startsWith("/.cache/") || rest.includes("/node_modules/")) return null;
  return existsSync(snapshot + rest.split("?")[0]) ? snapshot + rest : null;
}

export function snapshotPin(snapshot) {
  const pinned = new Set();
  return {
    name: "semio-local:snapshot-pin",
    enforce: "pre",
    async resolveId(source, importer, options) {
      if (!importer?.startsWith(snapshot + "/")) return null;
      const found = await this.resolve(source, importer, { ...options, skipSelf: true });
      const id = found && !found.external ? pinnedPath(snapshot, importer, found.id) : null;
      if (!id) return found;
      if (pinned.size === 0) console.warn(`[snapshot-pin] reading ${snapshot} instead of the live tree`);
      pinned.add(id);
      return { ...found, id };
    },
  };
}
