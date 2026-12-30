import {strict as assert} from "node:assert";
import {resolve,dirname} from "node:path";
import {parse} from "smol-toml";
const editor=resolve("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const manifestPath=resolve(editor,"📦️packages/🦀️rust/Cargo.toml");
const manifest=parse(await Bun.file(manifestPath).text()) as {test:Array<{name:string;path:string}>};
const row=manifest.test.find(row=>row.name==="natural_file_law");
assert.ok(row);
const entry=resolve(dirname(manifestPath),row.path);
const source=await Bun.file(entry).text();
const unit=await Bun.file(resolve(editor,"🧪️tests/🔬️unit/🦀️.rs")).text();
for(const name of ["natural_idf_file_opens_in_the_energy_editor_and_saves_back_identically","natural_idf_file_with_diagnostics_is_refused_with_the_diagnostic_named","open_file_offers_epjson_and_gbxml_beside_idf","natural_epjson_and_gbxml_files_open_and_a_generic_xml_file_is_refused_whole"]) {
  assert.match(source,new RegExp("fn "+name+"\\("));
  assert.ok(!unit.includes("fn "+name+"("));
}
for(const match of source.matchAll(/include_str!\("([^"]+)"\)/g)) assert.ok(await Bun.file(resolve(dirname(entry),match[1]!)).exists(),match[1]);
assert.equal((source.match(/#\[test\]/g)??[]).length,4);
console.log("Natural file test target, unique ownership and fixture paths verified");
