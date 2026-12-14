/** 🏠️ Contract: every command of a compile health round runs the native public entry of the user installation, never the bootstrap launcher a long-lived sidecar names first on its PATH (it serves `cargo` through the TypeScript door, which refuses it); an explicit binary and a machine without an installation are left alone.
 * @see ../../🏠️environment/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {healthEnvironmentV1,healthNativeEntryV1} from "../../🏠️environment/🟦️.ts";

test("the round binds repo to the native entry of the installation unless a binary is chosen or none is installed",()=>{
 const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-health-entry-")));
 try{
  const bin=join(directory,".local","bin");mkdirSync(bin,{recursive:true});writeFileSync(join(bin,"repo"),"");
  const entry=healthNativeEntryV1({},directory,"darwin");
  expect(entry).toBe(join(bin,"repo"));
  expect(healthNativeEntryV1({},join(directory,"nobody"),"darwin")).toBeUndefined();
  expect(healthEnvironmentV1({PATH:"/launcher"},()=>entry)).toEqual({PATH:"/launcher",SEMIO_REPO_BINARY:entry});
  expect(healthEnvironmentV1({SEMIO_REPO_BINARY:"chosen"},()=>entry)).toEqual({SEMIO_REPO_BINARY:"chosen"});
  expect(healthEnvironmentV1({PATH:"/launcher"},()=>undefined)).toEqual({PATH:"/launcher"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
