import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm} from "node:fs/promises";
import {join,resolve} from "node:path";

const processRoot=resolve("🧰️framework/🔨️modules/🏃️process");
const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/REWRITING-PRODUCTION-RELEASE/🗑️generated");
const native=await import(join(processRoot,"📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts"));
const mapping=await import(join(processRoot,"📦️artifacts/🏗️native-build/💾️storage/🔒️mapping/🟦️.ts"));
const testing=await import(join(processRoot,"🧪️testing/📥️invocation/🟦️.ts"));
const issuer=await import(join(processRoot,"🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
testing.declareBuildTestEnvelopeV1({owner:"mapping-roster-proof",maximumElapsedMilliseconds:60000,capabilities:{artifacts:true}});
test("actual child traversal retains every observed mapping through replay",()=>testing.withBuildTestInvocationV1(async original=>{
 await mkdir(base,{recursive:true});const directory=await mkdtemp(join(base,"mapping-roster-")),leases=join(directory,"leases"),parent=join(directory,"parent"),control=issuer.createIssuedResourceControlV1(original,"native:roster-proof",0);await mkdir(leases);await mkdir(parent);const rows=Array.from({length:33},(_,i)=>({root:join(directory,"child-"+i,"m"),image:join(directory,"child-"+i,"fixed.dmg"),device:"/dev/disk1"}));for(const row of rows)await mkdir(row.root,{recursive:true});const db=new Database(":memory:");
 try{const expected=db.query("SELECT count(*) n FROM json_each(?)").get(JSON.stringify(rows)) as {n:number};let reads=0;await mapping.withNativeStorageMappingReadV1({root:parent,identity:"parent",leaseDirectory:leases,control},()=>native.verifyChildRowsV1({before:rows,final:false,changes:[],tolerated:new Set(),observations:new Map(),texts:{orphanNotice:{en:"",de:""},orphanRetiredNotice:{en:"",de:""},unfundedNotice:{en:"",de:""}},isShard:()=>false,staged:()=>false,reap:async()=>{},write:()=>{},isDescendant:async()=>false,read:async row=>{reads++;return {...row};},attached:()=>true,live:()=>true,retire:()=>"",bind:(row,_observed,next)=>mapping.withNativeStorageMappingReadV1({root:row.root,identity:row.root,leaseDirectory:leases,control},next),settled:async()=>rows}));expect(reads).toBe(expected.n*2);}finally{db.close();await rm(directory,{recursive:true,force:true});}
}),30000);
