/** ⏳️ Contract: a capture waits for workspace members that are still being delivered, names them, and refuses by name when they never arrive.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{awaitWorkspaceMembersV1}from"../🟦️.ts";

test("a missing member is named until it arrives",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"member-wait-")),said:string[]=[];
 try{
  writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\nmembers=["late"]\n');
  const absent=()=>(Bun.TOML.parse(readFileSync(join(workspace,"Cargo.toml"),"utf8")) as{workspace:{members:string[]}}).workspace.members.filter(member=>!existsSync(join(workspace,member,"Cargo.toml")));
  expect(absent()).toEqual(["late"]);
  await awaitWorkspaceMembersV1({workspace,signal:new AbortController().signal,language:"en",report:line=>said.push(line),pause:async()=>{mkdirSync(join(workspace,"late"));writeFileSync(join(workspace,"late","Cargo.toml"),'[package]\nname="late"\n');}});
  expect(said).toEqual(["Waiting 0 s of at most 900 s for workspace members that are not on this machine yet: late"]);
  expect(absent()).toEqual([]);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});

test("a member that never arrives refuses by name, in the chosen language",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"member-wait-"));let now=0;
 try{
  writeFileSync(join(workspace,"Cargo.toml"),'[workspace]\nmembers=["late"]\n');
  await expect(awaitWorkspaceMembersV1({workspace,signal:new AbortController().signal,language:"de",report:()=>{},now:()=>now,pause:async()=>{now+=900000;}})).rejects.toThrow("Nach 900 s fehlen noch Workspace-Mitglieder: late");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
