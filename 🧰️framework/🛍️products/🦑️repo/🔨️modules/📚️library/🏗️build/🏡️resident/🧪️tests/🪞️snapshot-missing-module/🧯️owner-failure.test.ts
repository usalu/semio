/** 🪞️ A missing owner import in a held cut refreshes only when the corresponding live module exists. */
import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import {errorMessageV1,errorOfMessageV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
import retry from "./retry-cases.json";
import changed from "./owner-change.json";
import changedSchema from "./owner-change.schema.json";
import {snapshotRetryAllowedV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {failureRefusalV1} from "../../🏛️service/🧯️failure/🟨️.mjs";
import {snapshotOwnerMissingV1} from "../../🏛️service/🧯️failure/🪞️snapshot/🟨️.mjs";

test("a verified changed owner with a moved import refreshes once",()=>{
 const root=mkdtempSync(join(tmpdir(),"graph-owner-moved-")),live=join(root,"live"),cut=join(root,"cut"),source=join(cut,"owner","a.ts"),liveSource=join(live,"owner","a.ts"),missing=join(cut,"owner","old.json");
 try{
  expect(new Ajv().validate(changedSchema,changed)).toBe(true);
  mkdirSync(dirname(source),{recursive:true});mkdirSync(dirname(liveSource),{recursive:true});writeFileSync(source,changed.old);writeFileSync(liveSource,changed.old);
  const error=Object.assign(new Error("Cannot find module '"+missing+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true,sha256:createHash("sha256").update(changed.old).digest("hex")});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  writeFileSync(liveSource,changed.repaired);writeFileSync(join(live,"owner","new.json"),changed.replacement);
  expect(Bun.resolveSync("./new.json",dirname(liveSource))).toBe(join(live,"owner","new.json"));
  const transported=errorOfMessageV1(errorMessageV1(error));
  expect(failureRefusalV1(transported,{liveRoot:live,snapshotRoot:cut,log:()=>{},logPath:"",root:live})).toMatchObject({code:"snapshot-stale",fields:{importer:"owner/a.ts",missing:"owner/old.json"}});
  expect(snapshotOwnerMissingV1({...error,sha256:"0".repeat(64)},{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  expect(snapshotRetryAllowedV1({},["target"],undefined,0,1)).toBe(true);
  expect(snapshotRetryAllowedV1({},["target"],undefined,1,1)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("owner source import in a mixed snapshot asks for a refresh only for its live counterpart",()=>{
 const root=mkdtempSync(join(tmpdir(),"graph-owner-cut-")),live=join(root,"live"),cut=join(root,"cut"),source=join(cut,"owner","a.ts"),missing=join(cut,"owner","b.ts"),liveTarget=join(live,"owner","b.ts");
 try{
  mkdirSync(dirname(source),{recursive:true});mkdirSync(dirname(liveTarget),{recursive:true});writeFileSync(source,'import "./b.ts";');writeFileSync(liveTarget,'export {};');
  const error=Object.assign(new Error("Cannot find module '"+missing+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/b.ts"});
  const transported=errorOfMessageV1(errorMessageV1(error));
  const refusal=failureRefusalV1(transported,{liveRoot:live,snapshotRoot:cut,log:()=>{},logPath:"",root:live});
  expect(refusal).toMatchObject({code:"snapshot-stale",retry:"later",fields:{importer:"owner/a.ts",missing:"owner/b.ts"}});
  expect(snapshotOwnerMissingV1(transported,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/b.ts"});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live})).toBeUndefined();
  expect(snapshotOwnerMissingV1({...error,source:join(root,"foreign.ts")},{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  writeFileSync(missing,'export {};');expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  rmSync(missing);rmSync(liveTarget);expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("only an unbatched single-target cut is retried once",()=>{
 for(const row of retry.cases)expect(snapshotRetryAllowedV1(row.snapshot?{}:undefined,row.targets,row.batch??undefined,row.count,row.maximum),row.id).toBe(row.allowed);
});


test.skipIf(process.platform==="win32")("snapshot mapping refuses links that escape either root",()=>{
 const root=mkdtempSync(join(tmpdir(),"graph-owner-links-")),live=join(root,"live"),cut=join(root,"cut"),outside=join(root,"outside");
 try{
  mkdirSync(join(cut,"owner"),{recursive:true});mkdirSync(join(live,"owner"),{recursive:true});mkdirSync(outside);
  const source=join(cut,"owner","a.ts");writeFileSync(source,"export {};\n");writeFileSync(join(outside,"b.ts"),"export {};\n");
  symlinkSync(outside,join(live,"owner","linked"));
  let target=join(cut,"owner","linked","b.ts"),error=Object.assign(new Error("Cannot find module '"+target+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  rmSync(join(live,"owner","linked"));mkdirSync(join(live,"owner","linked"));writeFileSync(join(live,"owner","linked","b.ts"),"export {};\n");
  symlinkSync(outside,join(cut,"owner","linked"));rmSync(join(outside,"b.ts"));
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("extensionless missing imports resolve inside the live tree before a cut is called stale",()=>{
 const root=mkdtempSync(join(tmpdir(),"graph-owner-extension-")),live=join(root,"live"),cut=join(root,"cut"),source=join(cut,"owner","a.ts"),target=join(cut,"owner","b"),liveTarget=join(live,"owner","b.ts");
 try{
  mkdirSync(dirname(source),{recursive:true});mkdirSync(dirname(liveTarget),{recursive:true});writeFileSync(source,'import "./b";');writeFileSync(liveTarget,'export {};');
  const error=Object.assign(new Error("Cannot find module '"+target+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true});
  expect(Bun.resolveSync("./b",join(live,"owner"))).toBe(liveTarget);
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/b.ts"});
  const refusal=failureRefusalV1(errorOfMessageV1(errorMessageV1(error)),{liveRoot:live,snapshotRoot:cut,log:()=>{},logPath:"",root:live});
  expect(refusal).toMatchObject({code:"snapshot-stale",fields:{importer:"owner/a.ts",missing:"owner/b.ts"}});
  writeFileSync(target+".ts",'export {};');expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  rmSync(target+".ts");rmSync(liveTarget);expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  const indexTarget=join(cut,"owner","c"),indexError=Object.assign(new Error("Cannot find module '"+indexTarget+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true});
  mkdirSync(join(live,"owner","c"));writeFileSync(join(live,"owner","c","index.ts"),'export {};');
  expect(Bun.resolveSync("./c",join(live,"owner"))).toBe(join(live,"owner","c","index.ts"));
  expect(snapshotOwnerMissingV1(indexError,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/c/index.ts"});
  mkdirSync(indexTarget);writeFileSync(join(indexTarget,"index.ts"),'export {};');expect(snapshotOwnerMissingV1(indexError,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
