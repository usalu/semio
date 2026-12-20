import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {dirname,resolve} from "node:path";
import {Database} from "bun:sqlite";
import {readRustSourceClosureV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import contract from "./grid2d-rule-owner.json";
const root="✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/";
const consumer=root+"🌱️create-tile/📦️packages/🦀️rust/",owner=root+"🚦️create-rule/📦️packages/🦀️rust/";
test("rule families share their established owner and fit the WASI production source boundary",async()=>{
 const mirror=await Bun.file(consumer+"🪞️mirror/🦀️.rs").text(),source=await Bun.file(owner+"🦀️.rs").text();
 expect(mirror).toContain("pub mod change_tile_symmetry {");
 expect(mirror).toContain("pub mod change_solver {");
 const db=new Database(":memory:");try{
 const rows=db.query("select value from json_each(?1) order by value").all(JSON.stringify(contract.modules)) as {value:string}[];
 for(const {value} of rows){expect(source).toContain(`pub mod ${value} {`);expect(mirror).toContain(`pub use ${contract.owner}::standards::v1::subsets::any::schema::mutations::${value};`);}
 }finally{db.close();}
 const entry=resolve(consumer+"🦀️.rs");const inputs=await readRustSourceClosureV1([entry],process.cwd(),["target_arch=wasm32","target_os=wasi","target_family=wasm","target_pointer_width=32","target_endian=little"],async path=>{try{return new Uint8Array(await readFile(path));}catch(e){if((e as NodeJS.ErrnoException).code==="ENOENT")return null;throw e;}},{manifestDirectory:dirname(entry),generated:()=>undefined},undefined,false);
 expect(rustSourceCountsV1(inputs).files).toBeLessThanOrEqual(contract.maxAuthoredFiles);
});
