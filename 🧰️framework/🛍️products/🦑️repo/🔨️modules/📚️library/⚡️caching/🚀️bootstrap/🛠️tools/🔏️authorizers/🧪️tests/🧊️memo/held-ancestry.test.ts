import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedStructureV1,readNxAuthorizerSourceV1} from "../../🟦️.ts";
import {createNxAuthorizerReadSessionV1,withNxAuthorizerReadSessionV1} from "../../🔒️read-session/🟦️.ts";

test("ordinary cold, verified replay and partial repair retain exact captured ancestry",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"anc-")),memo=join(root,"memo.json"),directory=join(root,"child");
 const entry="entry.ts",signal=AbortSignal.timeout(30000),modes:string[]=[];
 using oracle=new Database(":memory:");
 const run=()=>captureNxAuthorizerSourcesV1(root,entry,signal,{memo:{file:memo,served:mode=>modes.push(mode)}});
 try{
  mkdirSync(directory);writeFileSync(join(directory,"module.ts"),"export const value=1;");writeFileSync(join(root,entry),'export {value} from "./child/module.ts";');
  const cold=nxAuthorizerCapturedStructureV1(await run())!;
  const expected=oracle.query("select json_array('','child') as directories").get() as {directories:string};
  expect(cold.directories.map(row=>row.path)).toEqual(JSON.parse(expected.directories));
  expect(nxAuthorizerCapturedStructureV1(await run())).toEqual(cold);
  writeFileSync(join(directory,"module.ts"),"export const value=2;");
  expect(nxAuthorizerCapturedStructureV1(await run())).toEqual(cold);
  renameSync(directory,join(root,"retired"));mkdirSync(directory);writeFileSync(join(directory,"module.ts"),"export const value=2;");
  const fresh=nxAuthorizerCapturedStructureV1(await run())!;
  const now=statSync(directory,{bigint:true});
  expect(fresh.directories[1]).toEqual({path:"child",dev:String(now.dev),ino:String(now.ino)});
  expect(fresh.directories[1]).not.toEqual(cold.directories[1]);
  expect(modes).toEqual(["capture","memo","memo","capture"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a shared read session refuses to bind held bytes to a replacement parent",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"anc-")),directory=join(root,"child"),entry="child/module.ts";
 const signal=AbortSignal.timeout(30000),session=createNxAuthorizerReadSessionV1();
 try{
  mkdirSync(directory);writeFileSync(join(root,entry),"export const value=1;");
  const capture=()=>withNxAuthorizerReadSessionV1(session,()=>captureNxAuthorizerSourcesV1(root,entry,signal,{workspaceSources:true}));
  expect(nxAuthorizerCapturedStructureV1(await capture())).toBeDefined();
  renameSync(directory,join(root,"retired"));mkdirSync(directory);writeFileSync(join(root,entry),"export const value=1;");
  await expect(capture()).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("held and newly read sources cannot cross a replaced ancestor",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"anc-")),directory=join(root,"child"),session=createNxAuthorizerReadSessionV1(),signal=AbortSignal.timeout(30000);
 try{
  mkdirSync(directory);writeFileSync(join(directory,"one.ts"),"one");
  const read=(path:string)=>withNxAuthorizerReadSessionV1(session,()=>readNxAuthorizerSourceV1(root,path,signal));
  expect(new TextDecoder().decode(await read("child/one.ts"))).toBe("one");
  const original=statSync(directory,{bigint:true});renameSync(directory,join(root,"retired"));mkdirSync(directory);writeFileSync(join(directory,"one.ts"),"one");writeFileSync(join(directory,"two.ts"),"two");
  expect(statSync(directory,{bigint:true}).ino).not.toBe(original.ino);
  await expect(read("child/one.ts")).rejects.toThrow();
  await expect(read("child/two.ts")).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
