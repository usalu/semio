import { readdir, readFile, stat } from "node:fs/promises";
import { join } from "node:path";
const root = process.cwd();
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const snapshot = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"));
const { playgroundSourceEntriesV1 } = await import(join(root, repo, "🎛️commands/🛠️dev/📸️cut/🔤️entries/🟦️.ts"));
const { isJavascriptDependencyStageLinkV1 } = await import(join(root, repo, "🎛️commands/🛠️dev/📸️cut/🔗️dependency-stage/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(root, repo, "⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts"));
const { syncEnabledV1, setSyncEnabledV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts"));
const ticket = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END");
const signalPath = join(ticket, "🗑️generated/capture-go");
const beatPath = join(root, ".cache/f/boot/beat.json");
const beat = async () => JSON.parse(await readFile(beatPath, "utf8"));
const delay = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
const before = await syncEnabledV1(root);
if (!before) throw Error("Replica must already be enabled");
const first = await beat();
const controller = new AbortController();
let restored = false;
const restore = async () => { if (!restored) { restored = true; await setSyncEnabledV1(root, before); } };
process.on("SIGINT", () => controller.abort());
process.on("SIGTERM", () => controller.abort());
const timer = setTimeout(() => { controller.abort(); void restore(); }, 480_000);
try {
  await setSyncEnabledV1(root, false);
  const started = Date.now();
  while (true) {
    controller.signal.throwIfAborted();
    const current = await beat();
    if (Date.now() - started >= 2000 && current.pid === first.pid && current.turns > first.turns && current.wallMs >= started && current.step === "sync-paused" && !await syncEnabledV1(root)) break;
    await delay(250);
  }
  console.log(`READY ${signalPath}`);
  while (!await stat(signalPath).then(() => true, () => false)) { controller.signal.throwIfAborted(); await delay(250); }
  if (await syncEnabledV1(root)) throw Error("Replica resumed before capture");
  const entries = playgroundSourceEntriesV1(await readdir(root), new Set(snapshot.checkoutSnapshotProtocolV1().excludeRootEntries));
  const dependencyRoot = repositoryCachePartitionRootDataV1(root, "dependencies");
  const cut = await snapshot.captureCheckoutSnapshotV1({ workspace: root, entries, churn: "tolerant", omitGeneratedOutputLinks: true, omitGeneratedDependencyBindingLink: (path: string) => isJavascriptDependencyStageLinkV1(root, dependencyRoot, path), signal: controller.signal });
  const matcher = join(cut.root, "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema");
  for (const name of ["🦀️.rs", "🧭walk.rs"]) if (/drive::Settlement|metadata:None|self\.metadata/.test(await readFile(join(matcher, name), "utf8"))) throw Error(`Stale matcher: ${name}`);
  console.log(`CAPTURED ${JSON.stringify(cut)}`);
} finally { clearTimeout(timer); await restore(); console.log("SYNC RESTORED"); }
