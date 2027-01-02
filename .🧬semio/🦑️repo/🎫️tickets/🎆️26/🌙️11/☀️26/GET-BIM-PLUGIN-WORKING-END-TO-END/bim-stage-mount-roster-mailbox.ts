import { readFile, writeFile, mkdir } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";
const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "bim-mount-worker-bound-mailbox-stage");
const wire = join(generated, "bim-mount-roster-wire-stage");
const out = join(generated, "bim-mount-roster-mailbox-stage");
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const hostBytes = await readFile(join(base, "review.json"));
const wireBytes = await readFile(join(wire, "review.json"));
if (sha(hostBytes) !== "6e5fe8cd9fd883726fc83834981012a98eaa90287f998d099680292aca66f8f0" || sha(wireBytes) !== "41eb1b7c72a4f1fbe5e3fd8ada72fc84b7eaba3c7fa4f8d024594a58491d3184") throw Error("Staged review changed");
const host = JSON.parse(hostBytes.toString()), worker = JSON.parse(wireBytes.toString());
const mountPath = worker.changes.find((row: { path: string }) => row.path.endsWith("🪟️mount/🟦️.ts")).path;
const replace = (s: string, a: string, b: string) => { if (s.split(a).length !== 2) throw Error("Missing or repeated source anchor"); return s.replace(a, b); };
await mkdir(out, { recursive: true });
const changes = [];
for (const row of host.changes) {
  const previous = await readFile(join(base, row.after), "utf8");
  if (sha(previous) !== row.after) throw Error("Host object changed");
  let source: string;
  if (row.path.endsWith("mount-mailbox.ts")) {
    const path = relative(dirname(row.path), mountPath).split(sep).join("/");
    source = replace(await readFile(join(import.meta.dirname, "bim-mount-roster-mailbox.ts"), "utf8"), 'import type { MountTransition } from "./bim-mount-ingress";', 'import type { MountTransition } from "' + path + '";');
  } else {
    source = replace(previous, '      if (message.kind === "closeReceipt") return;', `      if (message.kind === "browser-actor-mount-transition-rejected") {
        if ("wire" in messageEvent.data && backboneWorkerRef.current === worker) mountMailbox.rejected(worker, message);
        return;
      }
      if (message.kind === "closeReceipt") return;`);
  }
  new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  const after = sha(source);
  await writeFile(join(out, after), source);
  changes.push({ ...row, before: row.after, after });
}
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", host: sha(hostBytes), wire: sha(wireBytes), changes }, null, 2) + "\n";
await writeFile(join(out, "review.json"), review);
console.log(JSON.stringify({ reviewSha256: sha(review), paths: changes.length }));
