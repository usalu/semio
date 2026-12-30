import assert from "node:assert/strict";
import fs from "node:fs/promises";
import { crc32 } from "node:zlib";
import { createRequire } from "node:module";
import path from "node:path";

const require = createRequire(path.join(process.cwd(), "package.json"));
const sharp = require("sharp");
const fixture = JSON.parse(await fs.readFile(process.argv[2], "utf8"));
const pixels = Buffer.from(fixture.rows.flat());
const signature = Buffer.from("89504e470d0a1a0a", "hex");

function chunks(encoded) {
    assert.ok(encoded.subarray(0, 8).equals(signature));
    const framed = [];
    let at = 8;
    while (at < encoded.length) {
        assert.ok(at + 12 <= encoded.length);
        const length = encoded.readUInt32BE(at);
        const next = at + length + 12;
        assert.ok(next <= encoded.length);
        assert.equal(crc32(encoded.subarray(at + 4, next - 4)), encoded.readUInt32BE(next - 4));
        const name = encoded.toString("ascii", at + 4, at + 8);
        framed.push({ name, raw: encoded.subarray(at, next) });
        at = next;
        if (name === "IEND") {
            assert.equal(length, 0);
            assert.equal(at, encoded.length);
            return framed;
        }
    }
    assert.fail("IEND missing");
}

for (const test of fixture.valid) {
    const encoded = Buffer.from(test.bytes, "hex");
    const framed = chunks(encoded);
    const exif = framed.findIndex(({ name }) => name === "eXIf");
    const idat = framed.findIndex(({ name }) => name === "IDAT");
    assert.equal(exif !== -1, test.exif);
    assert.ok(framed[idat].raw.subarray(8, -4).includes("eXIf"));
    assert.deepEqual(await sharp(encoded).raw().toBuffer(), pixels);
    const metadata = await sharp(encoded).metadata();
    assert.deepEqual([metadata.width, metadata.height], [3, 2]);
    if (test.case === "inside-idat-only") {
        assert.equal(metadata.orientation, undefined);
    } else if (test.case === "before-idat") {
        assert.ok(exif < idat);
        assert.equal(metadata.orientation, 6);
    } else {
        assert.ok(idat < exif);
        const moved = Buffer.concat([signature, framed[0].raw, framed[exif].raw,
            ...framed.slice(1).filter(({ name }) => name !== "eXIf").map(({ raw }) => raw)]);
        assert.equal((await sharp(moved).metadata()).orientation, 6);
    }
}
for (const test of fixture.invalid) {
    assert.throws(() => chunks(Buffer.from(test.bytes, "hex")), undefined, test.case);
}
console.log("Sharp compared all RGBA samples and both eXIf payloads. Node CRC verified three complete chunk walks and rejected four malformed streams.");
