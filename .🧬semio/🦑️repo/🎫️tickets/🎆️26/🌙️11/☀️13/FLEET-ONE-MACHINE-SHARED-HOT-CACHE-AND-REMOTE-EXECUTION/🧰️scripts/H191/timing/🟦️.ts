import {test} from "bun:test";
import {existsSync,lstatSync,readFileSync,readdirSync} from "node:fs";
import {dirname,join} from "node:path";
const root=(()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;})();
const skip=new Set(["node_modules","target","dist",".cache","🗑️generated","bazel-out",".nx",".git","generated"]);
const out:string[]=[];
test("TIMING: walk of one root at a time",()=>{
 for(const top of [".storybook","♻️mit-bestand","✏️s","🌎️hub","🎓️teaching","🏢️semio-tech","🧪️tests","🧰️framework"]){
  const t0=Date.now();let dirs=0,files=0,sources=0,bytes=0,deepest="";
  const walk=(d:string,depth:number)=>{let entries;try{entries=readdirSync(d,{withFileTypes:true});}catch{return;}dirs++;for(const e of entries){if(e.isSymbolicLink())continue;const p=join(d,e.name);if(e.isDirectory()){if(!skip.has(e.name))walk(p,depth+1);continue;}files++;if(/\.(ts|tsx|mts|js|mjs)$/u.test(e.name)){sources++;try{bytes+=readFileSync(p,"utf8").length;}catch{}}}};
  if(existsSync(join(root,top)))walk(join(root,top),0);
  out.push("TIMING "+top+" dirs="+dirs+" files="+files+" sources="+sources+" mb="+(bytes/1e6).toFixed(1)+" ms="+(Date.now()-t0));
 }
 throw new Error(out.join("\n"));
},900000);
