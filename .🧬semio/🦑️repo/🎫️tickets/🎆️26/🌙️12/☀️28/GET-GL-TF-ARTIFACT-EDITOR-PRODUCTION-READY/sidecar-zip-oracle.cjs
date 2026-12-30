const fs = require("node:fs");
const { unzipSync, strFromU8 } = require("fflate");
const f = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const files = unzipSync(Uint8Array.from(f.archive));
const doc = JSON.parse(strFromU8(files[f.root]));
const key = f.directory + "/" + decodeURIComponent(doc.buffers[0].uri.split(/[?#]/, 1)[0]);
if (key !== f.sidecar || doc.buffers[0].byteLength !== 13 || strFromU8(files[key]) !== "sidecar bytes") throw new Error("archive fixture mismatch");
console.log(`fflate verified ${key}, ${files[key].length} exact bytes`);
