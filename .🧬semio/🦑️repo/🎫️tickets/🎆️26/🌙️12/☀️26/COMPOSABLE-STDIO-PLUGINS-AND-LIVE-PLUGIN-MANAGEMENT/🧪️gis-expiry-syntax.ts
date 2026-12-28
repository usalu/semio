import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import Parser from "web-tree-sitter";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
const paths = [
  "🌎️hub/💡️inference/🧬️schema/🦀️.rs",
  "🌎️hub/💡️inference/🪶️sqlite/🧱️ledger-storage/🦀️.rs",
  "🌎️hub/💡️inference/🪶️sqlite/🎬️job-lifecycle/🦀️.rs",
  "🌎️hub/💡️inference/🪶️sqlite/🧪️tests/🔬️unit/🦀️.rs",
  "🌎️hub/🏗️bootstrap/💡️inference/🏭️assembly/🦀️.rs",
];
for (const path of paths) {
  const source = await readFile(resolve(path), "utf8");
  const tree = parser.parse(source);
  assert(tree && !tree.rootNode.hasError(), path);
  if (path.includes("assembly")) {
    const pause = source.indexOf("try_pause_runs()");
    const retained = source.indexOf("authority.retain().await");
    const sweep = source.indexOf("expire_active_jobs_step(now)");
    assert(pause >= 0 && pause < retained && retained < sweep);
    assert(source.includes("ledger.expire_active_jobs_step(now).map(|_| pause)"));
    assert(source.includes("let _pause = tokio::time::timeout"));
  }
  console.log("PASS " + path);
}
