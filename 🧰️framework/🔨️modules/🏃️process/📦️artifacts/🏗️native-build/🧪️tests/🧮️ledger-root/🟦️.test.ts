import {hermeticScratchRootV1} from "../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";
import {test,expect} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {withCargoArtifactPlanV1} from "../../🟦️.ts";

test("artifact ledger follows its owner rather than its captured source",async()=>{
 const base=hermeticScratchRootV1("native-build");if(!base)throw Error("Ticket output required");const root=mkdtempSync(join(resolve(base),"l"));const key="SEMIO_MACHINE_STATE_DIRECTORY",saved=process.env[key];
 const oracle=new Database(":memory:");
 try{expect(new Ajv({strict:true}).validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:4,items:{type:"object",required:["id","source","owner","state","expected"],properties:{id:{type:"string"},source:{type:"string"},owner:{type:"string"},state:{type:["string","null"]},expected:{type:"string"}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
 for(const row of fixture.cases){const dir=join(root,row.id),source=join(dir,row.source),owner=join(dir,row.owner);mkdirSync(source,{recursive:true});if(row.state)process.env[key]=join(root,"s");else delete process.env[key];
 await expect(withCargoArtifactPlanV1(join(source,"Cargo.toml"),[],{version:1,mode:"prototype",cwd:source,buildDirectory:join(dir,"b"),captureDirectory:join(dir,"c"),leaseDirectory:join(dir,"l"),budgetMs:1000},{ledgerWorkspace:owner,storage:undefined,control:undefined} as any,async()=>{})).rejects.toThrow();
 const actualRoot=(oracle.query("select case when ?1 is null then ?2 else ?3 end as root").get(row.state,owner,join(root,"s")) as {root:string}).root;expect(actualRoot).toBe(row.state?join(root,"s"):join(dir,row.expected));const expected=join(actualRoot,row.state?"f/phase-ledger":".cache/f/phase-ledger",process.pid+".jsonl");expect(existsSync(expected),row.id).toBe(true);expect(JSON.parse(readFileSync(expected,"utf8").trim().split("\n").at(-1)!).final).toBe(true);if(source!==owner&&row.state===null)expect(existsSync(join(source,".cache/f/phase-ledger")),row.id).toBe(false);}
 }finally{oracle.close();if(saved===undefined)delete process.env[key];else process.env[key]=saved;rmSync(root,{recursive:true,force:true});}
});
