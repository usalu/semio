import { readdir, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const framework = join(workspace, "🧰️framework");
const library = join(framework, "🛍️products/🦑️repo/🔨️modules/📚️library");
const playgroundCut = join(library, "🎛️commands/🛠️dev/📸️cut");
const { captureCheckoutSnapshotV1, checkoutSnapshotProtocolV1 } = await import(join(framework, "🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { playgroundSourceEntriesV1 } = await import(join(playgroundCut, "🔤️entries/🟦️.ts"));
const { isJavascriptDependencyStageLinkV1 } = await import(join(playgroundCut, "🔗️dependency-stage/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));

const excluded = new Set(checkoutSnapshotProtocolV1().excludeRootEntries);
const entries = playgroundSourceEntriesV1(await readdir(workspace), excluded);
const options = process.argv.slice(2);
const current = options.includes("--current");
const full = options.includes("--full");
if (new Set(options).size !== options.length || options.some(option => option !== "--current" && option !== "--full") || current && !full) throw Error("Use --full --current to capture the complete current Layout workspace");
const studio = "✏️s";
const pluginDirectory = "🔌️plugins";
const closure = full ? undefined : [
  ...entries.filter(entry => entry !== studio),
  ...(await readdir(join(workspace, studio))).filter(entry => entry !== pluginDirectory).map(entry => studio + "/" + entry),
  studio + "/" + pluginDirectory + "/📏️layout",
];
const dependencies = repositoryCachePartitionRootDataV1(workspace, "dependencies");
const controller = new AbortController();
const abort = () => controller.abort();
process.once("SIGINT", abort);
process.once("SIGTERM", abort);
try {
  const snapshot = await captureCheckoutSnapshotV1({
    workspace,
    entries,
    closure,
    churn: "tolerant",
    settle: false,
    omitGeneratedOutputs: true,
    omitGeneratedDependencyBindingLink: path => isJavascriptDependencyStageLinkV1(workspace, dependencies, path),
    signal: controller.signal,
    onProgress: event => console.log(event.text),
  });
  const result = { root: snapshot.root, digest: snapshot.digest };
  const output = join(import.meta.dirname, "🗑️generated");
  await mkdir(output, { recursive: true });
  await writeFile(join(output, current ? "layout-current-source.json" : "layout-host-source.json"), JSON.stringify(result) + "\n");
  console.log(JSON.stringify(result));
} finally {
  process.removeListener("SIGINT", abort);
  process.removeListener("SIGTERM", abort);
}
