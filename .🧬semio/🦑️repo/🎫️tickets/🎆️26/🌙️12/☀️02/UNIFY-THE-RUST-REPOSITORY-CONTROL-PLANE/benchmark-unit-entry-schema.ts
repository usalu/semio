/** ⏱️ Compare the actual compiled entry validator with Ajv on physical unit records. */
import {createHash} from "node:crypto";
import {readFileSync,readdirSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";

const root=process.cwd(),store=resolve(process.argv[2]!),limit=Number(process.argv[3]??2000);
const moduleRoot=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const schemaPath=join(moduleRoot,"📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json");
const schema=JSON.parse(readFileSync(schemaPath,"utf8"));
const {compileJsonSchemaSubset}=await import(join(root,"🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const own=compileJsonSchemaSubset({$ref:"#/definitions/Entry"},schema);
const ajv=new Ajv({strict:true}); ajv.addSchema(schema);
const reference=ajv.getSchema(`${schema.$id}#/definitions/Entry`)!;
const files:string[]=[];
outer:for(const shard of readdirSync(store,{withFileTypes:true}))if(shard.isDirectory())for(const key of readdirSync(join(store,shard.name),{withFileTypes:true}))if(key.isDirectory())for(const name of readdirSync(join(store,shard.name,key.name)))if(name.endsWith(".json")){files.push(join(store,shard.name,key.name,name));if(files.length>=limit)break outer;}
const valid=files.flatMap(path=>{try{const bytes=readFileSync(path),value=JSON.parse(bytes.toString());return own.validate(value).length===0&&reference(value)?[{path,bytes,value}]:[];}catch{return [];}}).sort((a,b)=>a.bytes.length-b.bytes.length);
if(valid.length<2)throw Error("Need two independently accepted physical entries");
const cases=[valid[0]!,valid.at(-1)!],digest=(b:Uint8Array)=>createHash("sha256").update(b).digest("hex");
const median=(x:number[])=>x.slice().sort((a,b)=>a-b)[Math.floor(x.length*.5)]!;
const p95=(x:number[])=>x.slice().sort((a,b)=>a-b)[Math.floor(x.length*.95)]!;
const cycles=100,rounds=30;
for(const sample of cases){
 const original=digest(sample.bytes),times:Record<string,number[]>={readParse:[],readParseOwn:[],readParseAjv:[],own:[],ajv:[]};
 const tasks:Record<string,()=>void>={
  readParse:()=>{JSON.parse(readFileSync(sample.path,"utf8"));},
  readParseOwn:()=>{if(own.validate(JSON.parse(readFileSync(sample.path,"utf8"))).length)throw Error("own rejected");},
  readParseAjv:()=>{if(!reference(JSON.parse(readFileSync(sample.path,"utf8"))))throw Error("Ajv rejected");},
  own:()=>{if(own.validate(sample.value).length)throw Error("own rejected");},
  ajv:()=>{if(!reference(sample.value))throw Error("Ajv rejected");},
 };
 for(let round=-5;round<rounds;round++)for(const [name,fn] of Object.entries(tasks)){const start=performance.now();for(let i=0;i<cycles;i++)fn();const elapsed=(performance.now()-start)*1000/cycles;if(round>=0)times[name]!.push(elapsed);}
 const fresh=readFileSync(sample.path);if(digest(fresh)!==original)throw Error("physical entry changed during measurement");
 const rows=Object.fromEntries(Object.entries(times).map(([name,values])=>[name,{medianUs:median(values),p95Us:p95(values)}]));
 console.log(JSON.stringify({file:sample.path,sha256:original,bytes:sample.bytes.length,dependencies:sample.value.dependencies.length,outputs:sample.value.outputs.length,environment:sample.value.environment.length,rounds,cycles,rows}));
}
console.log(JSON.stringify({sampled:files.length,accepted:valid.length,schemaSha256:digest(readFileSync(schemaPath)),method:"warm physical read, 5 warmup and 30 measured batches of 100; microseconds per operation"}));
