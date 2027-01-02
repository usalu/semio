import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const base = join(generated, "schedule-outline-disabled-guest-admission");
const output = join(generated, "bim-mount-first-presentation-only-stage");
const parent = "17a6e17d4f69734b9185c3501c8d06ca2dd218a005673d5a67d5d2cc31c08e75";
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

await edit("/🧱️worker-wire/🪟️mount/🟦️.ts", source => replace(source, "  admits(mount: MountTransition, revision: number): boolean {", `  /** 🖼️ Applies patch revision updates only after this incarnation presented its first frame. */
  paintPatch(mount: MountTransition, revision: number): boolean {
    const current = this.windows.get(mount.windowId);
    return !!current && current.painted !== null && this.paint(mount, revision);
  }

  admits(mount: MountTransition, revision: number): boolean {`));

await edit("/🩹️ui-patch-reconciliation/🟦️.ts", source => replace(source,
  "        const acknowledgeMountPaint = bindMountPaint(this.session.mountPaintReceiver(), offer);",
  `        const renderMounts = this.session.mountPaintReceiver();
        const acknowledgeMountPaint = bindMountPaint(renderMounts && {
          current: windowId => renderMounts.current(windowId),
          paint: (mount, revision) => renderMounts.paintPatch(mount, revision),
        }, offer);`));

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const bytes = JSON.stringify({ schema: review.schema, parent, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), bytes, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(bytes), parent, paths: changes.length }));
