/** 🪞️ A missing owner import in a held cut refreshes only when the corresponding live module exists. */
import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {errorMessageV1,errorOfMessageV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
import {snapshotOwnerMissingV1} from "../../🏛️service/🧯️failure/🪞️snapshot/🟨️.mjs";

test("owner source import in a mixed snapshot asks for a refresh only for its live counterpart",()=>{
 const root=mkdtempSync(join(tmpdir(),"graph-owner-cut-")),live=join(root,"live"),cut=join(root,"cut"),source=join(cut,"owner","a.ts"),missing=join(cut,"owner","b.ts"),liveTarget=join(live,"owner","b.ts");
 try{
  mkdirSync(dirname(source),{recursive:true});mkdirSync(dirname(liveTarget),{recursive:true});writeFileSync(source,'import "./b.ts";');writeFileSync(liveTarget,'export {};');
  const error=Object.assign(new Error("Cannot find module '"+missing+"'"),{code:"BUILD_SOURCE_UNPARSEABLE",source,unresolvedImport:true});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/b.ts"});
  const transported=errorOfMessageV1(errorMessageV1(error));
  expect(snapshotOwnerMissingV1(transported,{liveRoot:live,snapshotRoot:cut})).toEqual({importer:"owner/a.ts",missing:"owner/b.ts"});
  expect(snapshotOwnerMissingV1(error,{liveRoot:live})).toBeUndefined();
  expect(snapshotOwnerMissingV1({...error,source:join(root,"foreign.ts")},{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  writeFileSync(missing,'export {};');expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
  rmSync(missing);rmSync(liveTarget);expect(snapshotOwnerMissingV1(error,{liveRoot:live,snapshotRoot:cut})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
