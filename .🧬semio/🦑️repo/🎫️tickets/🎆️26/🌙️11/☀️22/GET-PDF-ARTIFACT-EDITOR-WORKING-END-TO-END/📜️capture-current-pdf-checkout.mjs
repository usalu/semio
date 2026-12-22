import { readdir, realpath } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const value = process.env.SEMIO_PDF_WORKSPACE;
if (!value || !isAbsolute(value) || resolve(value) !== value) throw Error("Absolute original PDF checkout required");
const origin = await realpath(value);
if (origin !== value) throw Error("Physical original PDF checkout required");

const library = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const cut = join(library, "🎛️commands/🛠️dev/📸️cut");
const load = path => import(pathToFileURL(join(origin, path)).href);
const stop = new AbortController();
const abort = () => stop.abort();
const signal = AbortSignal.any([stop.signal, AbortSignal.timeout(1_800_000)]);
process.once("SIGINT", abort);
process.once("SIGTERM", abort);

try {
  const [snapshot, selection, links, paths] = await Promise.all([
    load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),
    load(join(cut, "🔤️entries/🟦️.ts")),
    load(join(cut, "🔗️dependency-stage/🟦️.ts")),
    load(join(library, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts")),
  ]);
  const entries = selection.playgroundSourceEntriesV1(await readdir(origin), new Set(snapshot.checkoutSnapshotProtocolV1().excludeRootEntries));
  const dependencies = paths.repositoryCachePartitionRootDataV1(origin, "dependencies");
  await snapshot.withCheckoutSnapshotV1({
    workspace: origin,
    entries,
    churn: "tolerant",
    omitGeneratedOutputs: true,
    omitGeneratedDependencyBindingLink: path => links.isJavascriptDependencyStageLinkV1(origin, dependencies, path),
    settle: false,
    signal,
    onProgress: event => process.stderr.write(`${event.text}\n`),
    onEvent: message => process.stderr.write(`${message}\n`),
  }, async held => console.log(JSON.stringify({ origin, sourceDigest: held.digest, runtimeRoot: held.root, runtimeDigest: held.digest })));
} finally {
  process.removeListener("SIGINT", abort);
  process.removeListener("SIGTERM", abort);
}
