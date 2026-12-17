import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔗️relink.json";
import {decideDependencyOwnerLinkV1,relinkDependencyOwnerLinksV1,type DependencyOwnerLinkStateV1,type DependencyOwnerPartitionStateV1} from "../🟦️.ts";
import {registerDependencyConsumerV1} from "../../🔗️consumers/🟦️.ts";

const G=(c:string)=>c.repeat(64),scope="🌎️hub";

test("owner link decisions equal the python oracle on every fixture row",()=>{
 const oracle=spawnSync("python3",["-I",join(import.meta.dirname,"🔗️relink.py")],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const expected=JSON.parse(oracle.stdout) as string[];
 fixture.decisions.forEach((row,index)=>{expect(decideDependencyOwnerLinkV1(row.link as DependencyOwnerLinkStateV1,row.partition as DependencyOwnerPartitionStateV1),row.name).toBe(row.verdict);expect(row.verdict,row.name).toBe(expected[index]!);});
});

test.skipIf(process.platform==="win32")("ensure relinks a missing or wrong owner link from its ready partition and installs only for an absent or stale one",()=>{
 for(const row of fixture.owners){
  const base=realpathSync(mkdtempSync(join(tmpdir(),"adep14-"))),store=join(base,"store"),workspace=join(base,"checkout"),generation=G("a"),stage=join(store,"j",generation.slice(0,20)),target=join(stage,"node_modules"),other=join(store,"j",G("b").slice(0,20),"node_modules"),link=join(workspace,scope,"node_modules");
  try{
   mkdirSync(join(workspace,scope),{recursive:true});mkdirSync(other,{recursive:true});
   if(row.partition!=="absent"){mkdirSync(target,{recursive:true});writeFileSync(join(target,"package-a.txt"),"a");if(row.partition==="stale")symlinkSync(join(base,"gone"),join(target,"dangling"));}
   mkdirSync(stage,{recursive:true});
   const neutral=join(store,"consumer","neutral",scope,"node_modules");
   writeFileSync(join(stage,"bindings.json"),JSON.stringify({version:4,purpose:"current-dependency-source-owner-ready",scope,generation,bindings:[{sourceDirectory:neutral,targetDirectory:target}]}));
   registerDependencyConsumerV1(store,workspace,[{scope,generation,links:[scope+"/node_modules"]}]);
   if(row.link==="valid")symlinkSync(target,link,"dir");else if(row.link==="wrong")symlinkSync(other,link,"dir");else if(row.link==="directory")mkdirSync(link);
   const result=relinkDependencyOwnerLinksV1(store,workspace);
   expect(result.relinked.length>0,row.name).toBe(row.relinked);expect(result.install.length>0,row.name).toBe(row.install);
   const facts=(()=>{try{return lstatSync(link);}catch{return undefined;}})();
   const final=facts===undefined?"missing":facts.isSymbolicLink()?(realpathSync(link)===realpathSync(target)?"ready":"wrong"):"directory";
   expect(final,row.name).toBe(row.final);
   if(row.final==="ready")expect(realpathSync(readlinkSync(link).startsWith("/")?readlinkSync(link):join(workspace,scope,readlinkSync(link)))).toBe(realpathSync(target));
   expect(relinkDependencyOwnerLinksV1(store,workspace).relinked,row.name).toEqual([]);
  }finally{rmSync(base,{recursive:true,force:true});}
 }
});
