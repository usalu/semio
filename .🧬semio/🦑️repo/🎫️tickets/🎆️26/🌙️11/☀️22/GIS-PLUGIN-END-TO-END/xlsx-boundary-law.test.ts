import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve,dirname} from "node:path";
import {Database} from "bun:sqlite";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import law from "./xlsx-boundary-law.json" with {type:"json"};

test("XLSX owners retain finite wasm source boundaries",async()=>{
 const root=process.cwd(),db=new Database(":memory:");try{for(const unit of law.units){const manifest=unit.name==="commands"?resolve(dirname(unit.entry),"📦️packages/🦀️rust"):dirname(resolve(unit.entry)),rows=await readRustSourceClosureV1([unit.entry],root,["target_arch=wasm32","target_os=wasi","target_env=p2"],async path=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:manifest,generated:()=>{}}),lines=rows.reduce((sum,row)=>sum+row.activeLines,0);console.log(`${unit.name}: ${lines}/${law.max} active lines`);expect(db.query("select ? <= ? as within").get(lines,law.max)).toEqual({within:1});expect(lines).toBeLessThanOrEqual(law.max);}}finally{db.close();}
});
