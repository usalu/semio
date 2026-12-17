import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { plannedEdits } from "./stage-cnc-router-slot-records.mjs";

const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, {recursive: true});
const sources = ["🪚️machines-and-catalogs", "📐️document-records"];
const paths = [];
for (const [index, owner] of sources.entries()) {
    const source = plannedEdits.find(([path]) => path.includes(owner));
    assert(source, owner);
    const path = join(generated, "cnc-router-dispatch-" + index + ".rs");
    paths.push(path);
    await writeFile(path, source[2]);
}
const child = Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dir, "check-capability-record-dispatch.mjs"),...paths], {stdout:"inherit",stderr:"inherit"});
assert.equal(await child.exited, 0);
