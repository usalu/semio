import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const source = path.join(gen, "bim-pane-disabled-boundary-worker-provider");
const sourcePin = "f71268178f9d407dc8012b09bbd80c1f66f2a94a433e799b32be4ac6f3fd31c9";
const out = path.join(gen, "bim-pane-mount-snapshot-cache-stage");
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const bytes = fs.readFileSync(path.join(source, "review.json"));
assert.equal(sha(bytes), sourcePin);
const rows = JSON.parse(bytes.toString()).changes;
const row = rows.find(row => row.path.endsWith("/worker-wire/🪟️mount/🟦️.ts") || row.path.endsWith("/🧱️worker-wire/🪟️mount/🟦️.ts"));
assert(row);
const original = fs.readFileSync(path.join(source, row.after));
assert.equal(sha(original), row.after);

function edit(s, before, after) {
    assert.equal(s.split(before).length, 2, before);
    return s.replace(before, () => after);
}
let result = original.toString();
result = edit(result, "  private readonly windows = new Map<string, WindowState>();",
    "  private readonly windows = new Map<string, WindowState>();\n  private mountSnapshot: readonly MountTransition[] | null = null;");
result = edit(result, "  snapshotCurrent(): readonly MountTransition[] {\n    const mounts: MountTransition[] = [];",
    "  snapshotCurrent(): readonly MountTransition[] {\n    if (this.mountSnapshot !== null) return this.mountSnapshot;\n    const mounts: MountTransition[] = [];");
result = edit(result, "      if (state.current) mounts.push(Object.freeze({ ...state.current }));\n    }\n    return Object.freeze(mounts);",
    "      if (state.current) mounts.push(state.current);\n    }\n    this.mountSnapshot = Object.freeze(mounts);\n    return this.mountSnapshot;");
result = edit(result, "      if (this.activate) {\n        state.pending =",
    "      if (this.activate) {\n        this.mountSnapshot = null;\n        state.pending =");
result = edit(result, "    state.current = null;\n    state.painted = null;\n    state.pending = { event, closingMount: mount, running: null };",
    "    this.mountSnapshot = null;\n    state.current = null;\n    state.painted = null;\n    state.pending = { event, closingMount: mount, running: null };");
result = edit(result, "  private commit(state: WindowState, event: MountTransition): void {\n    state.sequence",
    "  private commit(state: WindowState, event: MountTransition): void {\n    this.mountSnapshot = null;\n    state.sequence");

fs.mkdirSync(out, { recursive: true });
const after = sha(result);
fs.writeFileSync(path.join(out, after), result);
const changes = [{ stage: row.stage, path: row.path, before: row.after, after, source: "object" }];
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", changes }, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(sha(review));
