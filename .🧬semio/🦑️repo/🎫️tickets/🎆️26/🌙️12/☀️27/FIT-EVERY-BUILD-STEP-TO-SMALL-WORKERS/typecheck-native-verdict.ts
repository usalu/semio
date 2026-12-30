/** ⚖️ The verdict of `repo typecheck` as live decides it (TypeScript 5.9.3) and as the switch stage decides it (7.0.2), each with its own configuration writer and reader, over the same green and red selections; exit 0 only when every pair agrees on status and on the lines with an error. Usage: bun typecheck-native-verdict.ts <mirror of the stage> (run from the repository root). */
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";

const root=process.cwd(),mirror=process.argv[2]!,module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts";
const sides={"5.9.3":await import(join(root,module)),"7.0.2":await import(join(mirror,module))};
const L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const green=[L+"/🏗️build/⚙️operations/🗜️runtime/🟦️.ts",L+"/🏗️build/⏯️steps/🟦️.ts"];
const faults=join(dirname(new URL(import.meta.url).pathname),"🗑️generated","verdict");
const {mkdirSync}=await import("node:fs");mkdirSync(faults,{recursive:true});
writeFileSync(join(faults,"red.ts"),['import {nothing} from "./not-there.ts";','export const size:number="x";','export const need:{a:number;b:number}=((value:{a:number})=>value)({a:1});','export const loose=(value)=>value;','export const absent=({} as {a:number}).b;','export enum Kind{One}','import "./absent.css";','export const hashed:number=Bun.hash("x").toString();','export const used=nothing;',""].join("\n"));
const red=relative(root,join(faults,"red.ts"));
const selections:Record<string,string[]>={green,red:[...green,red],laxer:[L+"/🏗️build/🏡️resident/🧪️tests/🚪️client/🧭️native-fallback/🟦️.test.ts"]};
const hold=(async(_options:unknown,body:(handle:{environment:Record<string,string>;preempted:undefined})=>Promise<unknown>)=>body({environment:{},preempted:undefined})) as never;
let agreed=true;
for(const [name,files] of Object.entries(selections)){
 const seen:Record<string,string>={};
 for(const [version,side] of Object.entries(sides)){
  const cache=mkdtempSync(join(tmpdir(),"verdict-"));
  try{
   const options={...side.typecheckArgumentsV1(files),noImporters:true};
   const result=await side.runTypecheckV1(root,{check:files,pairs:[]},options,"en",{cacheDirectory:cache,compile:(request:object)=>side.typecheckCompileV1({...request,capacity:hold})});
   const rows=result.diagnostics.map((row:{file:string;line:number;column:number;code:string})=>`${row.file.split("/").slice(-3).join("/")} ${row.line}:${row.column} ${row.code}`).sort();
   seen[version]=JSON.stringify([result.status,result.errors,result.elsewhere,[...new Set(rows.map((row:string)=>row.replace(/:\d+ TS\d+$/u,"")))]]);
   console.log(name,version,result.status,"files",result.files,"errors",result.errors,"elsewhere",result.elsewhere,"seconds",result.seconds);
   for(const row of rows)console.log("   ",row);
  }finally{rmSync(cache,{recursive:true,force:true});}
 }
 const same=seen["5.9.3"]===seen["7.0.2"];agreed&&=same;console.log(name,same?"SAME status and lines":"DIFFERENT");
}
process.exit(agreed?0:3);
