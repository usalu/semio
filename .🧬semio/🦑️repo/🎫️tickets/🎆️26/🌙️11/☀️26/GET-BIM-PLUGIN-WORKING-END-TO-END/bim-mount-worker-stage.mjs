import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const frozen = process.argv[2] === "--frozen";
if (process.argv.length > 2 && (!frozen || process.argv.length !== 3)) throw Error("Use --frozen to stage against the retained source");
const output = path.join(ticket, frozen ? '🗑️generated/bim-mount-worker-frozen-stage' : '🗑️generated/bim-mount-worker-stage');
const product = path.join(ticket, '🗑️generated/schedule-outline-document-product/review.json');
const digest = value => createHash('sha256').update(value).digest('hex');
let root = process.cwd();
if (frozen) {
  const receipt = await readFile(path.join(ticket, '🗑️generated/bim-candidate-source.json'));
  if (digest(receipt) !== "406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d") throw Error("Retained source receipt changed");
  root = JSON.parse(receipt).root;
}
const productBytes = await readFile(product);
const productReview = JSON.parse(productBytes);
if (digest(productBytes) !== "7b2dedaa030c4a268b910a50a52857d57eea9b71aa2921422555a36d7b9ce46f" || productReview.changes.length !== 144) throw Error("Product source selection changed");
const pins = {
  "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts": null,
  "🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts": "3536dbd82db88ab55fcfeb5cf8c1e215ccf1f9db43f82fc68cfbad9be4b2cf99",
  "🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts": "fd693bfea373339239c796daa960f8f9279842576fe4f87f071120dfab1e0eed",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🗃️state/🟦️.ts": "816a059add0614c51e1821aa95d12d2d18fbf38035a3e354f24f7c06df297463",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts": "90480bab3335945a9359598412c3044bcf873668a26baca81c020a6b7b0be0e7",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts": frozen
    ? "91017d057e6f206707102087d0b170b7ffdb4ad371c062d6298a65bc6205ad59"
    : "76a35c971b4ff2952dc864d030f45541976ee969d1b6f7b7ddac3ba203fd900d"
};
const paths = {
  module: '🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🪟️mount/🟦️.ts',
  wire: '🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts',
  messages: '🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts',
  state: '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🗃️state/🟦️.ts',
  facade: '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🟦️.ts',
  worker: '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts',
};
for (const entry of productReview.changes) if (Object.values(paths).includes(entry.path)) throw Error('Product already selects a Worker input: ' + entry.path);
const relative = (from, to) => { const p = path.relative(path.dirname(from), to).split(path.sep).join('/'); return p.startsWith('.') ? p : './' + p; };
const replace = (text, before, after) => { if (text.split(before).length !== 2) throw Error('Expected one insertion point: ' + before); return text.replace(before, after); };
await mkdir(output, { recursive: true });
const changes = [];
async function store(key, content, before) {
  if (before !== pins[paths[key]]) throw Error("Host source selection changed: " + paths[key]);
  const after = digest(content);
  await writeFile(path.join(output, after), content);
  changes.push({ path: paths[key], before, after, source: 'object', stage: 'host' });
}
const receiver = (await readFile(path.join(ticket, 'bim-mount-receiver.ts'), 'utf8')).replace("import type { MountTransition } from './bim-mount-ingress';", '');
await store('module', "export type MountTransition = Readonly<{ session: string; sequence: number; type: 'mount' | 'close'; windowId: string; kind: string; incarnation: string }>;\nexport type MountMessageV1<K extends 'browser-actor-mount-transition' | 'browser-actor-mount-transition-ack'> = Readonly<{ kind: K; scope: Readonly<{ spaceId: string; documentId: string }>; clientInstanceId: string; activationGeneration: string; transition: MountTransition }>;\n\nconst record = (value: unknown, keys: string[]): Record<string, unknown> => {\n  if (!value || typeof value !== 'object' || Array.isArray(value)) throw Error('Invalid mount message');\n  const object = value as Record<string, unknown>;\n  if (Object.keys(object).sort().join(',') !== keys.sort().join(',')) throw Error('Invalid mount message keys');\n  return object;\n};\nconst string = (value: unknown, max: number): string => {\n  if (typeof value !== 'string' || value.length < 1 || value.length > max) throw Error('Invalid mount message string');\n  return value;\n};\nexport function parseMountMessageV1<K extends 'browser-actor-mount-transition' | 'browser-actor-mount-transition-ack'>(raw: unknown, kind: K): MountMessageV1<K> {\n  const x = record(raw, ['kind', 'scope', 'clientInstanceId', 'activationGeneration', 'transition']);\n  if (x.kind !== kind) throw Error('Invalid mount message kind');\n  const scope = record(x.scope, ['spaceId', 'documentId']);\n  const t = record(x.transition, ['session', 'sequence', 'type', 'windowId', 'kind', 'incarnation']);\n  const generation = string(x.activationGeneration, 20);\n  if (!/^[1-9][0-9]*$/.test(generation) || BigInt(generation) > 0xffffffffffffffffn) throw Error('Invalid mount activation');\n  if (typeof t.sequence !== 'number' || !Number.isSafeInteger(t.sequence) || t.sequence < 1 || (t.type !== 'mount' && t.type !== 'close')) throw Error('Invalid mount event');\n  return { kind, scope: { spaceId: string(scope.spaceId, 512), documentId: string(scope.documentId, 512) }, clientInstanceId: string(x.clientInstanceId, 128), activationGeneration: generation, transition: { session: string(t.session, 128), sequence: t.sequence, type: t.type, windowId: string(t.windowId, 512), kind: string(t.kind, 512), incarnation: string(t.incarnation, 128) } };\n}\n" + '\n' + receiver, null);
let src = await readFile(path.join(root, paths.wire), 'utf8'), old = digest(src);
src = 'import { parseMountMessageV1 } from "./🪟️mount/🟦️.ts";\n' + src;
src = replace(src, '  if (parsed.kind === "browser-actor-view-state") return parseBrowserActorViewStateRequest(parsed);', '  if (parsed.kind === "browser-actor-mount-transition") return parseMountMessageV1(parsed, "browser-actor-mount-transition");\n  if (parsed.kind === "browser-actor-view-state") return parseBrowserActorViewStateRequest(parsed);');
src = replace(src, '  if (parsed.kind === "browser-actor-document-query-result") return parseBrowserDocumentQuery(parsed)', '  if (parsed.kind === "browser-actor-mount-transition-ack") return parseMountMessageV1(parsed, "browser-actor-mount-transition-ack");\n  if (parsed.kind === "browser-actor-document-query-result") return parseBrowserDocumentQuery(parsed)');
await store('wire', src, old);
src = await readFile(path.join(root, paths.messages), 'utf8'); old = digest(src);
src = 'import type { MountMessageV1 } from "../🧱️worker-wire/🪟️mount/🟦️.ts";\n' + src;
src = replace(src, 'export type BackboneWorkerRequest =', 'export type BackboneWorkerRequest =\n  | MountMessageV1<"browser-actor-mount-transition">');
src = replace(src, 'export type BackboneWorkerResponse =', 'export type BackboneWorkerResponse =\n  | MountMessageV1<"browser-actor-mount-transition-ack">');
await store('messages', src, old);
src = await readFile(path.join(root, paths.state), 'utf8'); old = digest(src);
src = 'import { MountReceiver, type MountMessageV1 } from "' + relative(paths.state, paths.module) + '";\n' + src;
src = replace(src, '  private readonly retiredWindowIds = new Set<string>();', '  private mountReceiver: MountReceiver | null = null;\n  private mountOwnerChild: DocumentBrowserActorChild | null = null;\n  private readonly retiredWindowIds = new Set<string>();');
src = replace(src, '  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {', `  async receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> {
    const child = this.child;
    if (child === null || !this.ownsCurrentChild(child) || this.artifact.openClientInstanceId !== request.clientInstanceId || this.generation.toString() !== request.activationGeneration || this.scope.spaceId !== request.scope.spaceId || this.scope.documentId !== request.scope.documentId) throw Error("mount owner retired");
    if (request.transition.type === "mount" && (this.observedWindows.get(request.transition.windowId) !== request.transition.kind || !this.windowKeys.has(request.transition.kind))) throw Error("mount roster mismatch");
    if (this.mountReceiver === null) {
      this.mountOwnerChild = child;
      this.mountReceiver = new MountReceiver(request.transition.session, async () => { throw Error("mount settlement unavailable"); });
    }
    if (this.mountOwnerChild !== child) throw Error("mount child retired");
    await this.mountReceiver.receive(request.transition);
    if (!this.ownsCurrentChild(child) || this.mountOwnerChild !== child || this.artifact.openClientInstanceId !== request.clientInstanceId) throw Error("mount owner retired");
  }

  private ownsCurrentChild(child: DocumentBrowserActorChild): boolean {`);
await store('state', src, old);
src = await readFile(path.join(root, paths.facade), 'utf8'); old = digest(src);
src = 'import type { MountMessageV1 } from "' + relative(paths.facade, paths.module) + '";\n' + src;
src = replace(src, '  refreshHostView(): void {', '  receiveMountTransition(request: MountMessageV1<"browser-actor-mount-transition">): Promise<void> { return this.hub.session.receiveMountTransition(request); }\n  refreshHostView(): void {');
await store('facade', src, old);
src = await readFile(path.join(root, paths.worker), 'utf8'); old = digest(src);
src = 'const MOUNT_AUTHORITY_ENABLED = false;\n' + src;
src = replace(src, 'request.kind === "browser-actor-view-state" ||', 'request.kind === "browser-actor-mount-transition" || request.kind === "browser-actor-view-state" ||');
src = replace(src, '    case "browser-actor-view-state": {', `    case "browser-actor-mount-transition": {
      if (!MOUNT_AUTHORITY_ENABLED) break;
      const state = artifactState(request.scope.documentId, request.scope.spaceId);
      const reservation = state?.openClientInstanceId === request.clientInstanceId ? state.browserActorReservation : null;
      if (!reservation) break;
      void reservation.receiveMountTransition(request).then(() => {
        const current = artifactState(request.scope.documentId, request.scope.spaceId);
        if (current?.openClientInstanceId === request.clientInstanceId && current.browserActorReservation === reservation) post({ ...request, kind: "browser-actor-mount-transition-ack" });
      }, () => {});
      break;
    }
    case "browser-actor-view-state": {`);
await store('worker', src, old);
await writeFile(path.join(output, 'review.json'), JSON.stringify({ schema: 'semio.bim.source-layer-review/v1', baseProductReviewSha256: digest(productBytes), baseProductChanges: productReview.changes.length, changes }, null, 2) + '\n');
console.log(JSON.stringify({base: digest(productBytes), changes}, null, 2));
