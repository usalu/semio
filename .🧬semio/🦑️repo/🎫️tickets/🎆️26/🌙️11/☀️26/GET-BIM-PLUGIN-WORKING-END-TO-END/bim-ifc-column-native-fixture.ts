import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const pin = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "bim-ifc-column-type-profile-stage");
const frozen = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(pin(frozen), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const { root } = JSON.parse(frozen.toString("utf8"));
const ifc = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc";
const frames = join(root, ifc, "🧭️frames", "🦀️.rs");
assert.equal(pin(await readFile(frames)), "a8edc42aa1d3f41ba93cf3b6ca92103315cc1881378f9ac64ec0c15dd2fceddd");
const review = await readFile(join(stage, "review.json"));
assert.equal(pin(review), "5696d0f186e5726fbc14a522fde0a873f97349d54c9a773670aeead2d7254c8f");
const [row] = JSON.parse(review.toString("utf8")).changes;
assert.equal(row.path, ifc + "/🏗️elements/🦀️.rs");
const source = await readFile(join(stage, row.after));
assert.equal(pin(source), row.after);
const code = source.toString("utf8");
const start = code.indexOf("fn column_frame(");
const end = code.indexOf("\nfn column(", start);
const test = code.indexOf("#[cfg(test)]\nmod column_frame_tests");
assert.ok(start >= 0 && end > start && test > end);
const harness = `extern crate self as semio_s_artifact_bim_model_examples;
#[path = ${JSON.stringify(frames.replace(/\\\\/g, "/"))}]
mod ifc_frames;
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod io { pub mod import {
    pub mod ifc { pub mod frames { pub use crate::ifc_frames::Rigid; } }
} } } } } }
struct Point2 { x: f64, y: f64 }
${code.slice(start, end)}
${code.slice(test)}
`;
const path = join(generated, "ifc-column-frame-native.rs");
await writeFile(path, harness);
console.log(path);
