import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {enrolMeshV1} from "../🟨️.mjs";

test("the boot enrols the machine through the mesh enrol verb of the installed gate, bounded, and only reports when there is no gate or the runner fails",()=>{
 const root=mkdtempSync(join(tmpdir(),"enrol-"));
 try{
  const calls:{command:string;args:string[];timeout:number}[]=[];
  const run=(command:string,args:string[],options:{timeout:number})=>{calls.push({command,args,timeout:options.timeout});return {status:0};};
  expect(enrolMeshV1({directory:join(root,"none"),worktree:"/w",run})).toEqual({ok:false,status:null});
  expect(calls.length).toBe(0);
  const directory=join(root,"mesh");mkdirSync(directory);writeFileSync(join(directory,"mesh.mjs"),"");
  expect(enrolMeshV1({directory,worktree:"/w",runtime:"node",run})).toEqual({ok:true,status:0});
  expect(calls).toEqual([{command:"node",args:[join(directory,"mesh.mjs"),"enrol","--worktree","/w"],timeout:120_000}]);
  expect(enrolMeshV1({directory,worktree:"/w",run:()=>({status:3})})).toEqual({ok:false,status:3});
  expect(enrolMeshV1({directory,worktree:"/w",run:()=>{throw new Error("x");}})).toEqual({ok:false,status:null});
 }finally{rmSync(root,{recursive:true,force:true});}
});
