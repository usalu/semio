import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-stable-presented-paint");
const output = join(generated, "bim-first-paint-challenge-stage");
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const bytes = await readFile(join(base, "review.json"));
if (sha(bytes) !== "127468bf6336eb2c16242a7cf6c46276cb1c67c39fd450c2730d503fd64e0d1f") throw Error("Base review changed");
const review = JSON.parse(bytes.toString());
const replace = (s: string, a: string, b: string) => { if (s.split(a).length !== 2) throw Error("Source anchor changed: " + a); return s.replace(a,b); };
const changes: {path:string;before:string;after:string;source:string;stage:string}[] = [];
await mkdir(output, {recursive:true});
async function edit(suffix: string, transform: (s:string)=>string) {
  const row = review.changes.find((row:{path:string}) => row.path.endsWith(suffix));
  if (!row) throw Error("Missing source: " + suffix);
  const original = await readFile(join(base,row.after),"utf8");
  if (sha(original) !== row.after) throw Error("Invalid source: " + suffix);
  const source = transform(original);
  new Bun.Transpiler({loader:"ts"}).transformSync(source);
  const after = sha(source);
  changes.push({path:row.path,before:row.after,after,source:"object",stage:"host"});
  await writeFile(join(output,after),source);
}
await edit("🧱️worker-wire/🪟️mount/🟦️.ts", source => source + `
export type MountPaintChallengeV1 = Omit<MountPaintReceiptV1, "kind"> & Readonly<{ kind: "browser-actor-mount-paint-challenge"; challenge: string }>;
export type MountPaintChallengeAckV1 = Omit<MountPaintChallengeV1, "kind"> & Readonly<{ kind: "browser-actor-mount-paint-challenge-ack" }>;
export type MountPaintChallengeConfirmedV1 = Omit<MountPaintChallengeV1, "kind"> & Readonly<{ kind: "browser-actor-mount-paint-challenge-confirmed" }>;
type PaintChallengeKind = MountPaintChallengeV1["kind"] | MountPaintChallengeAckV1["kind"] | MountPaintChallengeConfirmedV1["kind"];
type PaintChallengeMessage<K extends PaintChallengeKind> = Omit<MountPaintChallengeV1, "kind"> & Readonly<{ kind: K }>;
/** 🎟️ Validates the exact challenged presentation, its mount and canonical patch receipt. */
export function parseMountPaintChallengeV1<K extends PaintChallengeKind>(raw: unknown, kind: K): PaintChallengeMessage<K> {
  const x = record(raw, ["kind", "scope", "clientInstanceId", "verifiedSurfaceId", "activationGeneration", "instanceId", "receipt", "mount", "surface", "revision", "challenge"]);
  if (x.kind !== kind || (kind !== "browser-actor-mount-paint-challenge" && kind !== "browser-actor-mount-paint-challenge-ack" && kind !== "browser-actor-mount-paint-challenge-confirmed")) throw Error("Invalid challenge kind");
  const challenge = string(x.challenge, 16);
  if (!/^[1-9][0-9]*$/.test(challenge) || !Number.isSafeInteger(Number(challenge))) throw Error("Invalid paint challenge");
  const { kind: _, challenge: __, ...rest } = x;
  const { kind: ___, ...paint } = parseMountPaintReceiptV1({ ...rest, kind: "browser-actor-mount-paint" });
  return { ...paint, kind, challenge };
}

/** 🪪 Owns bounded per-window challenges for one activation; the caller checks the acknowledged patch before issuing. */
export class MountPaintChallenges {
  private sequence = 0;
  private readonly pending = new Map<string, { binding: string; challenge: string }>();
  constructor(private readonly receiver: MountReceiver, private readonly isCurrent: (binding: Omit<MountPaintChallengeV1, "kind" | "challenge">) => boolean, private readonly limit = 4096) {
    if (!Number.isSafeInteger(limit) || limit < 1 || limit > 4096) throw Error("Invalid challenge capacity");
  }
  issue(binding: Omit<MountPaintChallengeV1, "kind" | "challenge">): MountPaintChallengeV1 | null {
    const candidate = parseMountPaintChallengeV1({ ...binding, kind: "browser-actor-mount-paint-challenge", challenge: "1" }, "browser-actor-mount-paint-challenge");
    if (!same(this.receiver.current(candidate.surface), candidate.mount)) return null;
    const { kind: _, challenge: __, ...value } = candidate;
    if (!this.isCurrent(value)) return null;
    const key = JSON.stringify(value);
    const previous = this.pending.get(candidate.surface);
    if (previous?.binding === key) return JSON.parse(previous.challenge);
    if (!previous && this.pending.size >= this.limit) return null;
    if (this.sequence >= Number.MAX_SAFE_INTEGER) return null;
    const issued = { ...value, kind: "browser-actor-mount-paint-challenge" as const, challenge: String(++this.sequence) };
    this.pending.set(candidate.surface, { binding: key, challenge: JSON.stringify(issued) });
    return JSON.parse(JSON.stringify(issued));
  }
  acknowledge(raw: MountPaintChallengeAckV1): MountPaintChallengeConfirmedV1 | null {
    const ack = parseMountPaintChallengeV1(raw, "browser-actor-mount-paint-challenge-ack");
    const pending = this.pending.get(ack.surface);
    if (!pending) return null;
    const issued = JSON.parse(pending.challenge) as MountPaintChallengeV1;
    if (JSON.stringify({ ...ack, kind: "browser-actor-mount-paint-challenge" }) !== JSON.stringify(issued)) return null;
    const { kind: _, challenge: __, ...binding } = ack;
    if (!same(this.receiver.current(ack.surface), ack.mount) || !this.isCurrent(binding) || !this.receiver.paint(ack.mount, ack.revision)) return null;
    return { ...ack, kind: "browser-actor-mount-paint-challenge-confirmed" };
  }
  retire(mount: MountTransition): void {
    const pending = this.pending.get(mount.windowId);
    if (pending && same((JSON.parse(pending.challenge) as MountPaintChallengeV1).mount, mount)) this.pending.delete(mount.windowId);
  }
}
`);
await edit("📨️worker-messages/🟦️.ts", source => {
  source = replace(source, "MountMessageV1, MountRejectionV1, MountPaintReceiptV1", "MountMessageV1, MountRejectionV1, MountPaintReceiptV1, MountPaintChallengeV1, MountPaintChallengeAckV1, MountPaintChallengeConfirmedV1");
  source = replace(source, "export type BackboneWorkerRequest =", "export type BackboneWorkerRequest =\n  | MountPaintChallengeAckV1");
  return replace(source, "export type BackboneWorkerResponse =", "export type BackboneWorkerResponse =\n  | MountPaintChallengeV1\n  | MountPaintChallengeConfirmedV1");
});
await edit("🧱️worker-wire/🟦️.ts", source => {
  source = replace(source, "parseMountMessageV1, parseMountRejectionV1, parseMountPaintReceiptV1", "parseMountMessageV1, parseMountRejectionV1, parseMountPaintReceiptV1, parseMountPaintChallengeV1");
  source = replace(source, '  if (parsed.kind === "browser-actor-mount-transition")', '  if (parsed.kind === "browser-actor-mount-paint-challenge-ack") return parseMountPaintChallengeV1(parsed, "browser-actor-mount-paint-challenge-ack");\n  if (parsed.kind === "browser-actor-mount-transition")');
  return replace(source, '  if (parsed.kind === "browser-actor-mount-paint")', '  if (parsed.kind === "browser-actor-mount-paint-challenge") return parseMountPaintChallengeV1(parsed, "browser-actor-mount-paint-challenge");\n  if (parsed.kind === "browser-actor-mount-paint-challenge-confirmed") return parseMountPaintChallengeV1(parsed, "browser-actor-mount-paint-challenge-confirmed");\n  if (parsed.kind === "browser-actor-mount-paint")');
});
const manifest = JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:sha(bytes),changes},null,2)+"\n";
await writeFile(join(output,"review.json"),manifest);
console.log(JSON.stringify({reviewSha256:sha(manifest),changes}));
