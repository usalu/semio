import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landBindOverlayV1} from "../../../🪟️overlay/🟦️.ts";
import {readLandPolicyV1} from "../../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const put=(root:string,files:Record<string,string>)=>{for(const[path,text]of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};

test("the nested packages of a real folder resolve into the overlay as the python oracle resolves them (fixture, language-agnostic)",()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-dependencies-")),live=join(directory,"live"),overlay=join(directory,"overlay"),nested=join(overlay,fixture.folder,"node_modules");
 try{
  put(live,fixture.files);put(overlay,fixture.overlay);
  for(const[path,target]of Object.entries(fixture.links)){mkdirSync(dirname(join(live,path)),{recursive:true});symlinkSync(target,join(live,path),"junction");}
  symlinkSync(join(live,fixture.folder,"node_modules"),nested,"junction");
  for(let pass=0;pass<2;pass++){
   landBindOverlayV1(live,overlay,readLandPolicyV1(),new Set([fixture.folder,"🧰️framework"]));
   expect(lstatSync(nested).isSymbolicLink()).toBe(false);
   const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),live,overlay],{encoding:"utf8"});
   expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
   expect(readFileSync(join(nested,"@scope/ui/index.js"),"utf8")).toBe("staged");
  }
  for(const[path,target]of Object.entries(fixture.links))expect(readlinkSync(join(live,path))).toBe(target);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
