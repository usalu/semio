/** 🪵️ Contract: the log of the host service lives in the machine state directory when it is known, and preparing it keeps the newest `keep` host logs there.
 * @see ../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import vector from"./🔣️.json"with{type:"json"};
import{appendServiceExitRowV1,readServiceExitRowsV1}from"../../🧾️exit-log/🟨️.mjs";
import{hostEndpointsV1,hostLogPathV1,prepareHostLogV1}from"../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const oracle=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"}).stdout);

test("the path of the log follows the machine state directory",()=>{
 vector.path.forEach((row,at)=>{expect(hostLogPathV1(row.state,row.directory,row.tag)).toBe(row.log);expect(row.log).toBe(oracle.paths[at]);});
 const state=mkdtempSync(join(tmpdir(),"hl-"));
 try{const found=hostEndpointsV1("impl",{SEMIO_MACHINE_STATE_DIRECTORY:state,TMPDIR:tmpdir()},"linux",undefined,state);expect(found.log).toBe(join(found.identity.state,"f","host-log","host-"+found.tag+".log"));expect(found.exits).toBe(join(found.identity.state,"f","host-log"));expect(found.exits.startsWith(found.directory)).toBe(false);mkdirSync(found.exits,{recursive:true});appendServiceExitRowV1(found.exits,{event:"exit",at:1,reason:"fixture"});expect(readFileSync(join(found.exits,"exit.log"),"utf8")).toBe(JSON.stringify({event:"exit",at:1,reason:"fixture"})+"\n");expect(readServiceExitRowsV1(found.exits).map(row=>row.reason)).toEqual(["fixture"]);}finally{rmSync(state,{recursive:true,force:true});}
});

test("preparing the log creates its directory and keeps the newest host logs",()=>{
 const state=mkdtempSync(join(tmpdir(),"hl-")),directory=join(state,"f","host-log");
 try{
  mkdirSync(directory,{recursive:true});
  for(let at=0;at<vector.existing;at++){const file=join(directory,"host-"+at.toString(16).padStart(12,"0")+".log");writeFileSync(file,"");utimesSync(file,new Date(1000+at*1000),new Date(1000+at*1000));}
  writeFileSync(join(directory,"unrelated.txt"),"");
  prepareHostLogV1(join(directory,vector.own));
  expect(readdirSync(directory).filter(name=>name.startsWith("host-")).sort()).toEqual(oracle.kept);
  expect(readdirSync(directory)).toContain("unrelated.txt");
  prepareHostLogV1(join(state,"fresh","host-aaaaaaaaaaaa.log"));
  expect(readdirSync(join(state,"fresh"))).toEqual([]);
 }finally{rmSync(state,{recursive:true,force:true});}
});

test("without a declared machine state the log and the exit rows live under the .cache of the checkout, not in the swept runtime folder",()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"hl-root-"))),runtime=realpathSync(mkdtempSync(join(tmpdir(),"hl-run-")));
 try{
  const found=hostEndpointsV1("impl",{XDG_RUNTIME_DIR:runtime},"linux",undefined,root);
  expect(found.identity.state).toBe("");
  expect(found.log).toBe(join(root,".cache","f","host-log","host-"+found.tag+".log"));expect(found.exits).toBe(join(root,".cache","f","host-log"));
  expect(found.log.startsWith(found.directory)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(runtime,{recursive:true,force:true});}
});
