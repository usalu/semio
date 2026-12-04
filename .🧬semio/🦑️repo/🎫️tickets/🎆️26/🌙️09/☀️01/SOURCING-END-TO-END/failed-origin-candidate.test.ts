import limits from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/👁️drift/🔣️.json" with {type:"json"};
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {failedLiveCargoSourceV1,recordFailedCargoPackageV1} from "./failed-origin-candidate.ts";
import fixture from "./failed-origin-cases.json" with {type:"json"};
const hash=(value:string)=>createHash("sha256").update(value).digest("hex");
test("failure source selection matches the independent SQLite predicate",async()=>{
 const db=new Database(":memory:"),snapshot=resolve("snapshot"),origin=resolve("live"),digest=hash("old");
 try{for(const row of fixture.cases){let reads=0;const actual=await failedLiveCargoSourceV1(snapshot,origin,new Map(row.admitted?[[resolve(snapshot,row.source),digest]]:[]),new Map(row.authenticated?[[row.source,digest]]:[]),[],new Set(),()=>row.cancelled,async()=>{reads++;return {sha256:hash(row.changed?"new":"old")};});const oracle=db.query("select ?1 and ?2 and ?3 and ?4 and not ?5 as drift").get(+row.admitted,+row.authenticated,+!row.source.startsWith("../"),+row.changed,+row.cancelled) as {drift:number};expect(Boolean(actual),row.name).toBe(Boolean(oracle.drift));expect(Boolean(actual),row.name).toBe(row.drift);if(actual)expect(actual.path).toBe(join(origin,row.source));if(!row.admitted||!row.authenticated||row.cancelled||row.source.startsWith("../"))expect(reads).toBe(0);}}finally{db.close();}
});
test("unreadable inputs and bounded scans do not invent drift",async()=>{const snapshot=resolve("snapshot"),digest=hash("old"),admitted=new Map([[join(snapshot,"one.rs"),digest],[join(snapshot,"two.rs"),digest]]),rows=new Map([["one.rs",digest],["two.rs",digest]]);expect(await failedLiveCargoSourceV1(snapshot,resolve("live"),admitted,rows,[],new Set(),()=>false,async()=>{throw Error("unreadable");})).toBeUndefined();const many=Array.from({length:limits.maximumInputs+1},(_,index)=>join(snapshot,`other/${index}.rs`)),manyAdmitted=new Map(many.map(path=>[path,digest])),manyRows=new Map(many.map(path=>[path.slice(snapshot.length+1),digest]));let reads=0;expect(await failedLiveCargoSourceV1(snapshot,resolve("live"),manyAdmitted,manyRows,[],new Set(),()=>false,async()=>({sha256:++reads>limits.maximumInputs?hash("new"):digest}))).toBeUndefined();expect(reads).toBe(limits.maximumInputs);});
test("cancellation while observing prevents drift",async()=>{const snapshot=resolve("snapshot"),digest=hash("old");let cancelled=false;const result=await failedLiveCargoSourceV1(snapshot,resolve("live"),new Map([[join(snapshot,"main.rs"),digest]]),new Map([["main.rs",digest]]),[],new Set(),()=>cancelled,async()=>{cancelled=true;return {sha256:hash("new")};});expect(result).toBeUndefined();});

test("stable physical live bytes prove a failed dependency mismatch",async()=>{
 const {mkdtemp,mkdir,writeFile,rm}=await import("node:fs/promises"),{observePhysicalFileV1}=await import(resolve("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🟦️.ts"));
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","failed-origin-")),snapshot=join(root,"snapshot"),live=join(root,"live"),tail="dependency/pack-value.rs",digest=hash("old");
 try{await mkdir(join(live,"dependency"),{recursive:true});await writeFile(join(live,tail),"new");const control={maxBytes:1024,maxWork:32,chunkBytes:128,cancelled:()=>false,remainingMs:()=>10000,onProgress:()=>{}};const actual=await failedLiveCargoSourceV1(snapshot,live,new Map([[join(snapshot,tail),digest]]),new Map([[tail,digest]]),[],new Set(),()=>false,path=>observePhysicalFileV1(path,control));expect(actual).toEqual({path:join(live,tail),expected:digest,observed:hash("new")});}finally{await rm(root,{recursive:true,force:true});}
});

test("Cargo error package and its graph dependencies outrank unrelated earlier inputs",async()=>{
 const snapshot=resolve("snapshot"),live=resolve("live"),digest=hash("old"),pack=join(snapshot,"package/pack-value.rs"),dep=join(snapshot,"dependency/src.rs"),unrelated=join(snapshot,"unrelated.rs"),inputs=[unrelated,pack,dep];
 const units=[{id:"failed",packageId:"path+file:///snapshot/package#failed@0.1.0",provenance:{kind:"workspace"},sourceInputs:[{path:pack,digest}],dependencies:[{unit:"dep"}]},{id:"dep",packageId:"path+file:///snapshot/dependency#dep@0.1.0",provenance:{kind:"workspace"},sourceInputs:[{path:dep,digest}],dependencies:[]}],failed=new Set<string>();
 recordFailedCargoPackageV1({reason:"compiler-message",package_id:units[0]!.packageId,message:{level:"error",spans:[{file_name:"../../foreign.rs"}]}},units,failed);
 recordFailedCargoPackageV1({reason:"compiler-message",package_id:"path+file:///foreign#bad",message:{level:"error"}},units,failed);
 recordFailedCargoPackageV1({reason:"compiler-artifact",package_id:units[1]!.packageId,message:{level:"error"}},units,failed);
 const reads:string[]=[],actual=await failedLiveCargoSourceV1(snapshot,live,new Map(inputs.map(path=>[path,digest])),new Map(inputs.map(path=>[path.slice(snapshot.length+1),digest])),units,failed,()=>false,async path=>{reads.push(path);return {sha256:hash("new")};});
 expect([...failed]).toEqual([units[0]!.packageId]);expect(reads).toEqual([join(live,"package/pack-value.rs")]);expect(actual?.path).toBe(join(live,"package/pack-value.rs"));
 const dependencyReads:string[]=[];const dependency=await failedLiveCargoSourceV1(snapshot,live,new Map(inputs.map(path=>[path,digest])),new Map(inputs.map(path=>[path.slice(snapshot.length+1),digest])),units,failed,()=>false,async path=>{dependencyReads.push(path);return {sha256:path.endsWith("src.rs")?hash("new"):digest};});expect(dependency?.path).toBe(join(live,"dependency/src.rs"));expect(dependencyReads).toEqual([join(live,"package/pack-value.rs"),join(live,"dependency/src.rs")]);
});

test("actual publication source closure includes the pack-value module before compilation",async()=>{
 const {readFile}=await import("node:fs/promises"),{readRustSourceClosureV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
 const base=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication"),entry=join(base,"🦀️.rs"),manifest=join(base,"📦️packages/🦀️rust"),target=join(base,"📥️lifted/🧵️operation-wire/🧳️receiving/pack-value.rs");
 const inputs=await readRustSourceClosureV1([entry],resolve("."),[],async path=>{try{return await readFile(path);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:manifest,generated:()=>{},compilerGenerated:()=>{}},undefined,false);
 expect(inputs.some(input=>resolve(input.path)===target)).toBe(true);
});

test("a failed package source behind more than the roster cap is checked first",async()=>{
 const snapshot=resolve("snapshot"),live=resolve("live"),digest=hash("old"),pack=join(snapshot,"package/pack-value.rs"),many=Array.from({length:limits.maximumInputs+1},(_,index)=>join(snapshot,`other/${index}.rs`)),inputs=[...many,pack],units=[{id:"failed",packageId:"path+file:///snapshot/package#failed@0.1.0",provenance:{kind:"workspace"},sourceInputs:[{path:pack,digest}],dependencies:[]}],failed=new Set<string>();
 recordFailedCargoPackageV1({reason:"compiler-message",package_id:units[0]!.packageId,message:{level:"error"}},units,failed);let reads=0;const actual=await failedLiveCargoSourceV1(snapshot,live,new Map(inputs.map(path=>[path,digest])),new Map(inputs.map(path=>[path.slice(snapshot.length+1),digest])),units,failed,()=>false,async path=>{reads++;return {sha256:path.endsWith("pack-value.rs")?hash("new"):digest};});expect(actual?.path).toBe(join(live,"package/pack-value.rs"));expect(reads).toBe(1);
});
