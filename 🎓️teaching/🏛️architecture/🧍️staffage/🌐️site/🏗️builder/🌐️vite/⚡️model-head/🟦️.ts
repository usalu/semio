/** ⚡ Emits per-category indexes for early discovery of direct model heads. */
import { createHash } from "node:crypto";
import { RECOVERY_REVISION_ATTRIBUTE } from "../../../../🎯️targets/⚛️react/🔨️modules/⚡️intent-preload/🟦️.ts";
import { STAFFAGE_HEAD_MODULE_PREFIX } from "../../../../🎯️targets/⚛️react/🌐️vite/🟦️.ts";

type Category = { readonly id: string; readonly folder: string };
type HeadChunk = { readonly facadeModuleId?: string | null; readonly fileName: string };
type HeadIndex = { readonly category: string; readonly file: string; readonly source: string };
const normalized = (name: string): string => name.replaceAll("\\", "/").replaceAll("\uFE0F", "");

/** 📇️ Maps an authored route to the hashed head already emitted by the release build. */
export function modelHeadHints(categories: readonly Category[], chunks: readonly HeadChunk[]): readonly HeadIndex[] {
  const categoryOf = new Map(categories.map(({ id, folder }) => [normalized(folder), id]));
  const groups = new Map<string, Map<string, string>>();
  for (const { facadeModuleId, fileName } of chunks) {
    if (!facadeModuleId?.startsWith(STAFFAGE_HEAD_MODULE_PREFIX)) continue;
    const [folder, authoredId] = normalized(facadeModuleId).split("/").slice(-3, -1);
    const category = categoryOf.get(folder!);
    if (category === undefined || authoredId === undefined) continue;
    const id = authoredId.replace(/^[^a-z]+/u, "");
    const group = groups.get(category) ?? new Map<string, string>();
    group.set(id, "/" + fileName);
    groups.set(category, group);
  }
  return [...groups.keys()].sort().map((category) => {
    const group = groups.get(category)!;
    const source = JSON.stringify(Object.fromEntries([...group.keys()].sort().map((id) => [id, group.get(id)!])));
    const hash = createHash("sha256").update(source, "utf8").digest("hex").slice(0, 16);
    return { category, file: `assets/staffage-model-heads-${category}-${hash}.json`, source };
  });
}

/** 🌐️ Starts a scoped hint without loading the app or navigating on lookup failure. */
export function modelHeadHintScript(indexes: Readonly<Record<string, string>>): string {
  return `(async () => {
    const indexes = ${JSON.stringify(indexes).replaceAll("<", "\\u003c")};
    const hash = location.hash;
    const connection = navigator.connection;
    if (!navigator.onLine || connection?.saveData || /^(slow-)?2g$/.test(connection?.effectiveType || "") ||
        !navigator.languages.some((language) => /^(de|en)(-|$)/i.test(language)) ||
        document.documentElement.hasAttribute(${JSON.stringify(RECOVERY_REVISION_ATTRIBUTE)})) return;
    const [address, query = ""] = hash.slice(1).split(/\\?(.*)/s, 2);
    const path = address.split("/").filter(Boolean);
    if (path.length !== 2 || !Object.hasOwn(indexes, path[0]) || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(path[1])) return;
    const options = new URLSearchParams(query);
    if (options.get("vp") !== "model" || options.has("dw") || options.get("vl") === "all") return;
    try {
      const response = await fetch(indexes[path[0]]);
      if (!response.ok) return;
      const rows = await response.json();
      const head = rows[path[1]];
      if (typeof head !== "string" || location.hash !== hash || !head.startsWith("/assets/") || !head.endsWith(".js")) return;
      const target = new URL(head, location.href);
      if (target.origin !== new URL(location.href).origin || !target.pathname.startsWith("/assets/")) return;
      const link = document.createElement("link");
      link.rel = "modulepreload";
      link.crossOrigin = "anonymous";
      link.href = target.href;
      document.head.append(link);
    } catch {}
  })();`;
}
