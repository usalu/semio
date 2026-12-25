import {readRustSourceClosureV1,rustSourceCountsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {readFileSync,existsSync,statSync} from "node:fs";
import {execFileSync} from "node:child_process";
const cfg=execFileSync("rustc",["--print","cfg"],{encoding:"utf8",cwd:"/Users/ueli/Documents/semio"}).trim().split("\n").map(l=>l.replace(/=(".*")$/u,(_,q)=>"="+JSON.parse(q)));
const root=process.env.HOME+"/.frz/ccy";
const out=[];
for(const entry of readFileSync(process.argv[2],"utf8").split("\n").filter(Boolean)){
 try{
  const inputs=await readRustSourceClosureV1([entry],root,cfg,async p=>existsSync(p)&&statSync(p).isFile()?new Uint8Array(readFileSync(p)):null,undefined,undefined,{manifestDirectory:entry.slice(0,entry.lastIndexOf("/")),generated:()=>undefined});
  out.push({entry:entry.split("✳️any/").pop().replace(/\/📦️packages.*/,""),...rustSourceCountsV1(inputs)});
 }catch(error){out.push({entry:entry.split("✳️any/").pop(),error:String(error).slice(0,200)});}
}
console.log(JSON.stringify(out));
