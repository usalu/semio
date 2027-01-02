import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-worker-terminal");
const output = join(generated, "bim-first-paint-custody-stage");
const parent = "e4f9d462fd64140c30a1645ea98c873b7257d9ac7287dd7c173fbdd19d83ba21";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const receipt = await readFile(join(base, "review.json"));
assert.equal(sha(receipt), parent);
type Row = { path: string; before: string; after: string; stage: string; source: string };
const review = JSON.parse(receipt.toString()) as { schema: string; changes: Row[] };
const changes: Row[] = [];
const objects = new Map<string, string>();

function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length, 2, before);
  return source.replace(before, after);
}

async function edit(suffix: string, transform: (source: string) => string) {
  const match = review.changes.filter(row => row.path.endsWith(suffix));
  assert.equal(match.length, 1, suffix);
  const row = match[0]!;
  assert.equal(row.stage, "host");
  const source = await readFile(join(base, row.after), "utf8");
  assert.equal(sha(source), row.after);
  const next = transform(source);
  new Bun.Transpiler({ loader: "ts" }).transformSync(next);
  const after = sha(next);
  changes.push({ ...row, before: row.after, after });
  objects.set(after, next);
}

await edit("/🏪️store/👷️worker/🟦️.ts", source => {
  source = replace(source,
  'request.kind === "browser-actor-mount-transition" || request.kind === "browser-actor-view-state"',
  'request.kind === "browser-actor-mount-transition" || request.kind === "browser-actor-mount-paint-challenge-ack" || request.kind === "browser-actor-view-state"');
  return replace(source, "        if (request.transition.type === \"mount\") {\n          const challenge = reservation.offerFirstPaint(request.transition);\n          if (challenge !== null) post(challenge);\n        }\n", "");
});

await edit("/🪟️browser-actor-messages/first-presentation-challenge.ts", source => {
  source = replace(source, "type Pending = { offer: MountPaintChallengeV1; presented?: () => boolean };", "type Pending = { offer: MountPaintChallengeV1; presented?: { current: () => boolean; resend: () => boolean } };");
  source = replace(source, "    const offer = { ...value,", `    const pending = this.pending.get(value.surface);
    if (pending && sameBinding(pending.offer, value)) {
      pending.presented?.resend();
      return true;
    }
    const offer = { ...value,`);
  source = replace(source, `      row.presented = current;
      let sent = false;
      try {
        sent = send({ ...row.offer, kind: "browser-actor-mount-paint-challenge-ack" });
        return sent;
      } finally {
        if (!sent) delete row.presented;
      }`, `      const resend = () => this.pending.get(mount.windowId) === row && current() &&
        this.receipts.matchesApplied(row.offer) && send({ ...row.offer, kind: "browser-actor-mount-paint-challenge-ack" });
      row.presented = { current, resend };
      let sent = false;
      try {
        sent = resend();
        return sent;
      } finally {
        if (!sent) delete row.presented;
      }`);
  source = replace(source, "if (!row?.presented?.() || !sameBinding(row.offer, value)) return false;", "if (!row?.presented?.current() || !sameBinding(row.offer, value)) return false;");
  return source;
});

await edit("/🧷️actor-reservation/🗃️state/🟦️.ts", source => replace(
  replace(source, "type MountPaintChallengeAckV1, type MountTransition", "type MountPaintChallengeAckV1"),
  `  offerFirstPaint(mount: MountTransition): MountPaintChallengeV1 | null {
    const receiver = this.mountPaintReceiver();
    const patch = this.acknowledgedMountPatches.get(mount.windowId);
    if (!MOUNT_AUTHORITY_ENABLED || !receiver || !patch || receiver.admits(mount, patch.revision)) return null;
    this.mountPaintChallenges ??= new MountPaintChallenges(receiver, binding => this.currentMountPatch(binding));
    return this.mountPaintChallenges.issue({ ...patch, mount });
  }`,
  `  offerFirstPaint(binding: InitialPaint): MountPaintChallengeV1 | null {
    const receiver = this.mountPaintReceiver();
    if (!MOUNT_AUTHORITY_ENABLED || !receiver || !this.currentMountPatch(binding) ||
        receiver.admits(binding.mount, binding.revision)) return null;
    this.mountPaintChallenges ??= new MountPaintChallenges(receiver, current => this.currentMountPatch(current));
    return this.mountPaintChallenges.issue(binding);
  }`));

await edit("/🧷️actor-reservation/🟦️.ts", source => replace(
  replace(source, "MountMessageV1, MountPaintChallengeAckV1, MountTransition", "MountMessageV1, MountPaintChallengeAckV1"),
  "  offerFirstPaint(mount: MountTransition) { return this.hub.session.offerFirstPaint(mount); }",
  ""));

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
