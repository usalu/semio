/** 🧾️ Verifies the active Draw model head against the pinned browser component. */
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { componentModelLayoutV1, readComponentModelHeadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";

export async function verifyDrawHead(expected: string) {
  const root = process.cwd(), cratePath = "🌎️hub/🧩️compositions/🖍️draw/🧩️component/📦️packages/🦀️rust";
  const layout = componentModelLayoutV1(resolve(repositoryCachePartitionRootDataV1(root, "products")), { version: 1, mode: "prototype", pluginId: "draw", cratePath });
  const head = readComponentModelHeadV1(JSON.parse(await readFile(layout.head, "utf8")));
  const model = join(layout.directory, head.generation), receipt = JSON.parse(await readFile(join(model, "🧾️receipt.json"), "utf8"));
  const hash = createHash("sha256"); for await (const chunk of createReadStream(join(model, "📦️component.wasm"))) hash.update(chunk);
  const sha = hash.digest("hex"); if (sha !== expected || receipt.wasmSha256 !== sha) throw Error(`Draw active head differs from expected ${expected}`);
  return { generation: head.generation, model, sha, semantic: receipt.semanticDescriptorSha256, sourceTreeDigest: receipt.sourceTreeDigest };
}
