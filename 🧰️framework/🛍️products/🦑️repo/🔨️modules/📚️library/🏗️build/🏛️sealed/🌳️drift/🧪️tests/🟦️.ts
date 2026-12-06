import Ajv from "ajv";
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readNativeFleetV1} from "../../../🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {sealedEntryOfV1,sealedHashV1,sealedTreeDriftV1,sealedTreeOfCaptureV1,writeSealedFileV1} from "../../🟦️.ts";
import {readFleetSealedV1} from "../../../🚢️fleet-status/📥️readers/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const executable=process.env.SEMIO_TEST_FLEET_READER;
test.skipIf(executable===undefined)("native drift matches descriptor bytes, directory listing order, freshness and manager scope",async()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-drift-"));
 const put=(name:string,text:string)=>{const file=join(root,name);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 try{
  for(const [name,text] of Object.entries(fixture.files))put(name,text);
  const own=createHash("sha256").update(JSON.stringify(fixture.listed)).digest("hex");
  expect(own).toBe(sealedHashV1(JSON.stringify(fixture.listed)));
  const at=new Date(5000),rootStat=lstatSync(root,{bigint:true});
  const captured=sealedTreeOfCaptureV1(root,Object.entries(fixture.files).map(([path,text])=>({path,sha256:createHash("sha256").update(text).digest("hex")})),{
   directories:[{path:"",dev:String(rootStat.dev),ino:String(rootStat.ino)}],observations:[{kind:"directory",path:fixture.listing,entries:fixture.listed as unknown as readonly (readonly [string,"f"])[]},...fixture.absent.map(path=>({kind:"absent" as const,path}))],
  })!;
  const input={executable:executable!,section:"sealed" as const,store:root,nowMs:8000};
  const check=(trees:unknown[],observed:unknown[],signal?:AbortSignal,notify?:()=>void)=>readNativeFleetV1({...input,signal,input:JSON.stringify({trees,stampedFiles:[fixture.manager]})},row=>{observed.push(row);notify?.();});
  const fresh:unknown[]=[];
  expect(await check([captured],fresh)).toBe(true);
  expect(fresh).toEqual([{type:"drift",index:0,changed:[]}]);
  const tree={...captured,absent:captured.absent.filter(path=>path!==fixture.manager)};
  for(const [name,text] of Object.entries(fixture.rewrite)){put(name,text);utimesSync(join(root,name),at,at);}
  put(fixture.listing+"/new.txt","listing change");put(fixture.appeared,"now present");
  expect(sealedTreeDriftV1(root,tree,undefined,{SEMIO_PACKAGE_MANAGER_JAVASCRIPT:"bun"})).toEqual({fresh:false,changed:fixture.expected});
  const observed:unknown[]=[];
  const validate=(name:string)=>new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/"+name});
  expect(validate("NativeDriftRequest")({trees:[tree],stampedFiles:[fixture.manager]})).toBe(true);
  expect(await check([tree],observed)).toBe(true);
  expect(observed).toEqual([{type:"drift",index:0,changed:fixture.expected}]);
  expect(validate("NativeDriftReading")(observed[0])).toBe(true);
  const controller=new AbortController(),partial:unknown[]=[];
  expect(await check([tree,tree],partial,controller.signal,()=>controller.abort())).toBe(false);
  expect(partial).toHaveLength(1);
  expect(partial[0]).toMatchObject({type:"drift",changed:fixture.expected});
  const refused:unknown[]=[];
  expect(await check([{...tree,absent:["../outside"]}],refused)).toBe(false);
  expect(refused).toEqual([]);

  const entry=sealedEntryOfV1(root,"tool/entry.ts"),digest="a".repeat(64),loader="b".repeat(64);
  writeSealedFileV1(entry.pointer,JSON.stringify({version:1,entry:entry.entry,digest,loader,bytes:40,files:4,promotedAtMs:200,previous:[]}));
  writeSealedFileV1(entry.receipt(digest),JSON.stringify({version:1,entry:entry.entry,digest,loader,tree,createdAtMs:200,changes:{previous:null,added:4,removed:0,changed:0,paths:[]},validation:{syntaxFiles:1,syntaxMilliseconds:2,loadMilliseconds:null}}));
  const publications:unknown[]=[];
  const facts=await readFleetSealedV1({root,environment:{SEMIO_FLEET_NATIVE_READER:executable,SEMIO_PACKAGE_MANAGER_JAVASCRIPT:"bun"},language:"en",now:()=>8000,publish:facts=>publications.push(facts.sealed?.entries[0]?.fresh)});
  expect(publications).toEqual([null,false]);
  expect(facts.sealed?.entries).toMatchObject([{digest,fresh:false,changed:fixture.expected.length}]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
