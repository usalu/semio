import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { unzipSync, zipSync } from "fflate";

const [workbook, directory] = process.argv.slice(2);
const members = unzipSync(readFileSync(workbook));
const target = "xl/workbook.xml";
assert.ok(members[target]);
const edited = new Uint8Array(members[target].length + 1);
edited.set(members[target]);
edited[edited.length - 1] = 32;
const controls = {
    repacked: members,
    changed: { ...members, [target]: edited },
    extra: { ...members, "unexpected.bin": Uint8Array.of(1) },
};

for (const [name, content] of Object.entries(controls)) {
    const packed = zipSync(content, { level: 0 });
    const decoded = unzipSync(packed);
    const names = Object.keys(members);
    const same = names.length === Object.keys(decoded).length
        && names.every(key => decoded[key] && Buffer.from(decoded[key]).equals(Buffer.from(members[key])));
    assert.equal(same, name === "repacked", name);
    writeFileSync(join(directory, name + ".xlsx"), packed);
}
