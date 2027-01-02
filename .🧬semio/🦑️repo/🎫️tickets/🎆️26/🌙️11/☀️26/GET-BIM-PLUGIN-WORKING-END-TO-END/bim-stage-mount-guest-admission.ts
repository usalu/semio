import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-pane-anchors-reviewed");
const output = join(generated, "bim-mount-guest-admission-stage");
const parent = "e6642f0178d8052941ba0afaa782b4614434f29ff8a99cc8e2aa516d92cb485e";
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

await edit("/🧱️worker-wire/🪟️mount/🟦️.ts", source => {
  source = replace(source, "  pending: { event: MountTransition; mount: MountTransition; running: Promise<MountTransition> | null } | null;", "  pending: { event: MountTransition; closingMount: MountTransition | null; running: Promise<MountTransition> | null } | null;");
  source = replace(source, "private readonly limit = 4096) {\n    if (!validText(session", "private readonly limit = 4096, private readonly activate?: (mount: MountTransition) => Promise<void>) {\n    if (!validText(session");
  source = replace(source, "      return this.finishClose(state);", "      return this.finishPending(state);");
  source = replace(source, "      state.sequence = event.sequence;\n      state.last = event;\n      state.current = event;\n      state.painted = null;", "      if (this.activate) {\n        state.pending = { event, closingMount: null, running: null };\n        return this.finishPending(state);\n      }\n      this.commit(state, event);");
  source = replace(source, "    state.pending = { event, mount, running: null };\n    return this.finishClose(state);", "    state.pending = { event, closingMount: mount, running: null };\n    return this.finishPending(state);");
  source = replace(source, `  private finishClose(state: WindowState): Promise<MountTransition> {
    const pending = state.pending!;
    if (pending.running) return pending.running;
    const running = Promise.resolve().then(() => this.settle(pending.mount, pending.event)).then(() => {
      state.sequence = pending.event.sequence;
      state.last = pending.event;
      state.pending = null;
      return pending.event;
    }).finally(() => { pending.running = null; });
    pending.running = running;
    return running;
  }`, `  private commit(state: WindowState, event: MountTransition): void {
    state.sequence = event.sequence;
    state.last = event;
    state.current = event.type === 'mount' ? event : null;
    state.painted = null;
    state.pending = null;
  }

  private finishPending(state: WindowState): Promise<MountTransition> {
    const pending = state.pending!;
    if (pending.running) return pending.running;
    const settle = () => {
      if (pending.closingMount) return this.settle(pending.closingMount, pending.event);
      if (!this.activate) throw Error('Mount activation unavailable');
      return this.activate(pending.event);
    };
    const running = Promise.resolve().then(settle).then(() => {
      this.commit(state, pending.event);
      return pending.event;
    }).finally(() => { pending.running = null; });
    pending.running = running;
    return running;
  }`);
  return source;
});

await edit("/🗃️state/mount-action-reservations.ts", source => {
  source = replace(source, "private readonly wait: Wait<Owner, Operation>) {\n    this.receiver", "private readonly wait: Wait<Owner, Operation>, activate?: (mount: MountTransition) => Promise<void>) {\n    this.receiver");
  return replace(source, "      await settle(mount, close);\n    });", `      await settle(mount, close);
      if (this.closed) throw Error("Mount reservation owner retired");
    }, 4096, activate && (async mount => {
      if (this.closed) throw Error("Mount reservation owner retired");
      await activate(mount);
      if (this.closed) throw Error("Mount reservation owner retired");
    }));`);
});

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
