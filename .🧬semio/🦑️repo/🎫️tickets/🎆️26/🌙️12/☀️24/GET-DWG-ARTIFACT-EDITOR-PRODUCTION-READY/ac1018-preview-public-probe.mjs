import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { homedir } from "node:os";
import { resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const source = "https://raw.githubusercontent.com/LibreDWG/libredwg/ebbefbf870006db9d4bc116276ab5466170bc74d/test/test-data/example_2004.dwg";
const extent = 187_890;
const expectedSource = "e72d5e86d5d36d64b08822fb25a46079f592fd895a6157b1b8d9b07775e06108";
const expectedPreviews = [
  { index: 3, length: 2088, sha256: "3e09a478876dd0da3df40ce58c95774abb245c252c7378671aea8c43b0e88b27" },
  { index: 4, length: 2088, sha256: "c0a5093fbe869177b1a645f3ab32dc3c0ff919293a17d026a9cceb38f3f0de04" },
];
const root = resolve(process.argv[2] ?? resolve(homedir(), ".bun/install/cache/@mlightcad/libredwg-web@0.10.1@@@1"));
const { LibreDwg, Dwg_File_Type } = await import(pathToFileURL(resolve(root, "dist/libredwg-web.js")).href);
const reader = await LibreDwg.create(resolve(root, "wasm") + sep);
const response = await fetch(source, { signal: AbortSignal.timeout(15_000), redirect: "error" });
assert.ok(response.ok && response.body, `Fixture fetch failed (${response.status})`);
const declared = response.headers.get("content-length");
if (declared !== null) assert.equal(Number(declared), extent);
const data = new Uint8Array(extent);
let offset = 0;
for await (const chunk of response.body) {
  assert.ok(chunk.byteLength <= extent - offset, "Fixture exceeded the pinned extent");
  data.set(chunk, offset);
  offset += chunk.byteLength;
}
assert.equal(offset, extent);
assert.equal(new TextDecoder().decode(data.subarray(0, 6)), "AC1018");
assert.equal(createHash("sha256").update(data).digest("hex"), expectedSource);

const drawing = reader.dwg_read_data(data.buffer, Dwg_File_Type.DWG);
assert.ok(drawing, "LibreDWG returned no drawing");
try {
  const blocks = reader.dwg_getall_BLOCK_HEADER(drawing);
  assert.equal(blocks.length, 16);
  const previews = blocks.flatMap((block, index) => {
    const bytes = reader.dwg_entity_block_header_get_preview(block);
    if (!bytes?.length) return [];
    return [{ index, length: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") }];
  });
  assert.deepEqual(previews, expectedPreviews);
  console.log(`Verified ${previews.length} AC1018 block previews from the pinned input`);
} finally {
  reader.dwg_free(drawing);
}
