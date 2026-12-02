/** 🔍️ Checks the active Draw model, exact emitter publication, and authored files needed for the PNG rerun. */
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { verifyDrawHead } from "./draw-browser-head-verify.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { componentModelLayoutV1, readComponentModelHeadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";

const [previous, emitter] = Bun.argv.slice(2);
if (!/^[0-9a-f]{64}$/.test(previous ?? "") || !/^[0-9a-f]{64}(?::[0-9a-f]{64}){2}$/.test(emitter ?? "")) throw Error("Expected the preceding Draw SHA and exact emitter binding");
const root = process.cwd();
const cratePath = "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust";
const products = resolve(repositoryCachePartitionRootDataV1(root, "products"));
const layout = componentModelLayoutV1(products, { version: 1, mode: "prototype", pluginId: "draw", cratePath });
const head = readComponentModelHeadV1(await Bun.file(layout.head).json());
const model = join(layout.directory, head.generation);
const module = join(products, "browser/prototype/modules/🖍️draw");
const receipt = await Bun.file(join(model, "🧾️receipt.json")).json();
if (receipt.wasmSha256 === previous) throw Error("The preceding prototype is still active");
await verifyDrawHead(receipt.wasmSha256);

const authored = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const inventory = new Map<string, string>((await Bun.file(join(module, "🧾️sources.json")).json()).rows);
const required = [
  ...[
    "🧬️schema/🎬️scene/📋️prepare/🦀️.rs",
    "🚪️io/📤️export/📦️owned/🦀️.rs",
    "✏️editor/🎮️commands/📤️export-document/🧵️export/🦀️.rs",
  ].map(path => authored + "/" + path),
  "🌎️hub/🧩️compositions/🖍️draw/🦀️.rs",
];
const sources = await Promise.all(required.map(async path => {
  const digest = createHash("sha256").update(await Bun.file(join(root, path)).bytes()).digest("hex");
  if (inventory.get(path) !== digest) throw Error("Published candidate source differs from " + path);
  return { path, digest };
}));
const check = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "verify-published-draw-receipt.ts"), model, module, emitter], {
  cwd: root, stdout: "pipe", stderr: "inherit",
});
const [code, output] = await Promise.all([check.exited, new Response(check.stdout).text()]);
if (code !== 0) throw Error("Candidate receipt verification exited " + code);
const published = JSON.parse(output.trim().split("\n").at(-1) ?? "");
if (published.sha !== receipt.wasmSha256) throw Error("Verified model differs from the active receipt");
await verifyDrawHead(published.sha);
console.log(JSON.stringify({ generation: head.generation, ...published, sources }));
