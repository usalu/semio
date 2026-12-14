import { lstat, readdir } from "node:fs/promises";
import { join } from "node:path";
import { componentModelLayoutV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
import { sourceCutProductsRootV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📂️paths/📸️source-cut/🟦️.ts";
const root = join(import.meta.dirname, "../../../../../../..", ".cache/b/p/m");
const plugins = [["note", "🌎️hub/🧩️compositions/🗒️note/🧩️component/📦️packages/🦀️rust"], ["gis", "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust"]];
const has = (p: string) => lstat(p).then(() => true, () => false);
for (const [pluginId, cratePath] of plugins) {
  const layout = componentModelLayoutV1(root, { version: 1, mode: "prototype", pluginId, cratePath });
  console.log(pluginId, layout.head, await has(layout.head));
}
console.log("cut root", await has(join(root, "c")) ? await readdir(join(root, "c")) : "absent", "example", sourceCutProductsRootV1(root, { version: 1, sourceDigest: "0".repeat(64) }));
console.log("browser/prototype", await readdir(join(root, "browser/prototype")));
