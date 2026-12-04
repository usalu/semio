import {test,expect} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {ensureCargoLockV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

test("immutable lock probe never repairs or updates its source",async()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("Ticket output required");const root=mkdtempSync(join(resolve(base),"l")),db=new Database(":memory:");
 try{expect(new Ajv({strict:true}).validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",items:{type:"object",required:["name","stale","accepted"],properties:{name:{type:"string"},stale:{type:"boolean"},accepted:{type:"boolean"}},additionalProperties:false}}},additionalProperties:false},fixture)).toBe(true);
 for(const row of fixture.cases){const manifest=join(root,"Cargo.toml"),lock=join(root,"Cargo.lock"),body='version = 4\n\n[[package]]\nname = "x"\nversion = "0.1.0"\n',before=row.name==="duplicates"?body+body.slice(body.indexOf("[[package]]")):body;writeFileSync(lock,before);const calls:string[][]=[],resources:string[]=[];
 const port={async run(args:readonly string[]){calls.push([...args]);if(args[0]==="locate-project")return{status:0,stdout:manifest,stderr:""};if(args[0]==="update")return{status:row.stale?1:0,stdout:"",stderr:row.stale?"error: cannot update the lock file because --locked was passed":""};return{status:1,stdout:"",stderr:""};},async tryHold(resource:string){resources.push(resource);return{release(){}}},async pause(){throw Error("unexpected wait")},report() {}};
 const result=await ensureCargoLockV1({workspaceRoot:root,manifest,receiptDirectory:null,language:"en",offline:true,force:true,immutable:true} as any,port).then(()=>true,()=>false);const oracle=db.query("select not ?1 as accepted").get(Number(row.stale)) as {accepted:number};expect(result).toBe(Boolean(oracle.accepted));expect(result).toBe(row.accepted);expect(readFileSync(lock,"utf8")).toBe(before);expect(resources).toEqual(["cargo-lock:"+root]);expect(calls.filter(x=>x[0]==="update").every(x=>x.includes("--locked"))).toBe(true);}
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
