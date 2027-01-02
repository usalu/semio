import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const dir = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧵️backbone-worker";
const route = dir + "/🟦️.ts";
const mailbox = dir + "/🪟️browser-actor-messages/mount-mailbox.ts";
const mountWire = "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts";
const native = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const worker = "cd209611d85c809d17ac4ddecd9ba38406d954df89be3f64354ff8e6bc6658ef";
const before = "3c6aeb3355ef2b53678df4994830cff04058ae83e0dd5636c490884d02646550";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const old = await readFile(join(generated, "bim-candidate-source-1625.json"));
const wireReview = await readFile(join(generated, "bim-mount-worker-frozen-stage/review.json"));
assert.equal(sha(old), native);
assert.equal(sha(wireReview), worker);
assert.ok(JSON.parse(wireReview.toString()).changes.some((row: { path: string }) => row.path === mountWire));
const root = JSON.parse(old.toString()).root;
const raw = await readFile(join(root, route));
assert.equal(sha(raw), before);
await assert.rejects(readFile(join(root, mailbox)), { code: "ENOENT" });

/** 🧵️ Replaces one verified source anchor. */
function insert(source: string, anchor: string, replacement: string): string {
  assert.equal(source.split(anchor).length, 2, "Shell Worker source anchor changed");
  return source.replace(anchor, replacement);
}

const wireImport = relative(dirname(mailbox), mountWire).split(sep).join("/");
const mailboxSource = insert(await readFile(join(ticket, "bim-mount-worker-mailbox.ts"), "utf8"),
  'import type { MountTransition } from "./bim-mount-ingress";', 'import type { MountTransition } from "' + wireImport + '";');
let source = insert(raw.toString(), 'import { type ScopedPresencePeerV1 }', 'import { MountWorkerMailbox, type MountWorkerRequest } from "./🪟️browser-actor-messages/mount-mailbox.ts";\nimport { type ScopedPresencePeerV1 }');
source = insert(source, '  const documentServiceInventoryRef', `  const mountMailboxRef = useRef<MountWorkerMailbox | null>(null);
  const mountMailbox = mountMailboxRef.current ??= new MountWorkerMailbox();
  const bindBrowserActorMount = useCallback((runtimeKey: string) => {
    const worker = backboneWorkerRef.current;
    const entry = openDocumentSessionsRef.current.get(runtimeKey);
    const retained = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
    if (!worker || !entry?.scope || !retained?.identity || entry.clientInstanceId !== retained.clientInstanceId ||
        entry.session.instanceId !== retained.sessionInstanceId || entry.scope.spaceId !== retained.scope.spaceId ||
        entry.scope.documentId !== retained.scope.documentId) return null;
    const { activationGeneration, clientInstanceId, scope, actions } = retained;
    const current = () => {
      const active = browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
      return backboneWorkerRef.current === worker && openDocumentSessionsRef.current.get(runtimeKey) === entry &&
        active?.actions === actions && active.activationGeneration === activationGeneration && active.clientInstanceId === clientInstanceId;
    };
    return (transition: MountWorkerRequest["transition"], signal: AbortSignal) =>
      mountMailbox.send(worker, { kind: "browser-actor-mount-transition", scope, clientInstanceId, activationGeneration, transition },
        request => worker.postMessage({ wire: encodeBackboneWorkerRequest(request) }), current,
        AbortSignal.any([signal, AbortSignal.timeout(30_000)]));
  }, [mountMailbox]);

  const documentServiceInventoryRef`);
source = insert(source, '      if (message.kind === "closeReceipt") return;', `      if (message.kind === "browser-actor-mount-transition-ack") {
        if ("wire" in messageEvent.data && backboneWorkerRef.current === worker) mountMailbox.acknowledge(worker, message);
        return;
      }
      if (message.kind === "closeReceipt") return;`);
source = insert(source, '    const failBrowserActorActions = () => {', `    const failBrowserActorActions = () => {
      mountMailbox.close(worker, Error("Worker mount delivery unconfirmed"));`);
source = insert(source, 'documentArchivePorts, receiveDocumentBackbone, retireBrowserActorUi]);', 'documentArchivePorts, receiveDocumentBackbone, retireBrowserActorUi, mountMailbox]);');
source = insert(source, 'documentServiceInventoryRef, ensureBackboneWorker\n', 'documentServiceInventoryRef, ensureBackboneWorker, bindBrowserActorMount\n');

const out = join(generated, "bim-mount-worker-bound-mailbox-stage");
const sources = [[mailbox, null, mailboxSource], [route, before, source]] as const;
await mkdir(out, { recursive: true });
const parser = new Bun.Transpiler({ loader: "ts" });
const changes = [];
for (const [path, before, content] of sources) {
  parser.transformSync(content);
  const after = sha(content);
  await writeFile(join(out, after), content);
  changes.push({ path, before, after, source: "object", stage: "host" });
}
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes, native, worker }, null, 2) + "\n";
await writeFile(join(out, "review.json"), review);
console.log(JSON.stringify({ reviewSha256: sha(review), paths: changes.length }));
