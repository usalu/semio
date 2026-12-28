import assert from "node:assert/strict";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {applyPatch} from "diff";
const dir=dirname(fileURLToPath(import.meta.url));
const spec=JSON.parse(readFileSync(join(dir,"🧫️brep-pack-alias.json"),"utf8"));
assert.ok(new Ajv().validate({type:"object",required:["package","rustLibrary","optionalFeature","requiredTrait","sites"],properties:{package:{const:"semio-framework-pack"},rustLibrary:{const:"pack"},optionalFeature:{const:"brep"},requiredTrait:{const:"crate::pack::snapshot::ArtifactPack"},sites:{const:2}}},spec));
const cargo=Bun.TOML.parse(readFileSync("✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml","utf8"));
const lib=Bun.TOML.parse(readFileSync("🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust/Cargo.toml","utf8"));
assert.ok(cargo.features[spec.optionalFeature]);assert.ok(cargo.dependencies[spec.package]);assert.equal(lib.lib.name,spec.rustLibrary);
assert.match(readFileSync("✏️s/🔌️plugins/🧱️block/🌉️hubs/🦀️.rs","utf8"),/pub use ::pack;/);
let source=readFileSync("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🦀️.rs","utf8");
if(process.argv.includes("--proposed")){source=applyPatch(source,readFileSync(join(dir,"🗑️generated","brep-pack-alias.patch"),"utf8"),{fuzzFactor:0});assert.notEqual(source,false)}
assert.equal(source.split(`use ${spec.requiredTrait};`).length-1,spec.sites);
assert.ok(!source.includes("semio_framework_pack::"));
console.log(`Ajv/Cargo alias oracle: ${spec.sites} optional BRep trait imports resolve through the owned ${spec.rustLibrary} facade`);
