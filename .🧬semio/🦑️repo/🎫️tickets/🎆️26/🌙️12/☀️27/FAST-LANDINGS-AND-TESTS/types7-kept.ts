/** 💾️ What the light type check keeps between runs: the compiler's build record of each part and side, and a cut of the file list that brings the same part back. The record only saves the compiler work: it reads every file of the program again, resolves every import again and takes a kept result only where the content still has the recorded version. It does NOT always judge the other files again when a declaration of the global scope changed, came or went (`types-kept-cases.json`: TypeScript 7.0.2 missed an error), so a record is used only while every file of the program that can declare something global is, byte for byte, the one it was made with. What a call loaded is never read from a kept record but from the list the call itself prints.
 * @see https://www.typescriptlang.org/tsconfig/#incremental */
import {createHash} from "node:crypto";
import {copyFileSync,existsSync,mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {basename,isAbsolute,join} from "node:path";

export const KEPT_BYTES=256*1024*1024;
const hash=(text:string):number=>createHash("sha256").update(text).digest().readUInt32BE(0);
export type Part=Readonly<{name:string;files:readonly string[]}>;

/** ✂️ Cuts a sorted list into parts of half to all of `per` files. A part ends after a file whose path says so, so a file that comes or goes changes its own part and at most the ones up to the next such end; the part is named by that file. */
export function parts(files:readonly string[],per:number):readonly Part[]{
 const least=Math.max(1,Math.floor(per/2)),every=Math.max(1,Math.floor(per/3)),cut:Part[]=[];
 let held:string[]=[];
 for(const file of files){
  held.push(file);
  const marked=hash(file)%every===0;
  if(held.length>=per||held.length>=least&&marked){cut.push({name:hash(file).toString(16),files:held});held=[];}
 }
 if(held.length)cut.push({name:"end",files:held});
 return cut;
}

type Request=Readonly<{configuration:string;includeProgram?:boolean;listOnly?:boolean}>;
type Outcome=Readonly<{status:number|null;output:string;files?:readonly string[]}>;

const moduleLine=/^(?:import\s*(?:type\s+)?[\w{*"']|export\s*(?:\{|\*|=|(?:default|const|let|var|function|class|type|interface|enum|abstract|async|declare|namespace|import|as)\b))/mu;

/** 🌍️ One digest over all files of a program that can change what other files see without being imported: every file without an import or export line at its margin, and every file that declares a global, a module or a namespace. It errs towards too many files. */
export function globalDigest(files:readonly string[]):string{
 const digest=createHash("sha256");
 for(const file of [...files].sort()){
  if(file.endsWith(".json"))continue;
  const text=readFileSync(file,"utf8");
  if(!moduleLine.test(text)||/\bdeclare\s+(?:global|module|namespace)\b/u.test(text))digest.update(file+"\n"+createHash("sha256").update(text).digest("hex")+"\n");
 }
 return digest.digest("hex");
}

/** 🔁️ One compiler call that starts from the kept record of `name`, else from the newest one of the same side and project, when the global files are the same, and keeps what it wrote. The compiler is asked for the list of its files first. In the folder of the call only a list of the files this call loaded is left, under the ending of a build record. */
export async function keptCompile<R extends Request>(store:string,side:string,name:string,request:R,compile:(request:R)=>Promise<Outcome>):Promise<Outcome>{
 const record=(JSON.parse(readFileSync(request.configuration,"utf8")) as {compilerOptions:{tsBuildInfoFile:string}}).compilerOptions.tsBuildInfoFile;
 const project=basename(request.configuration).replace(/-[^-]*$/u,""),kept=join(store,"kept"),prefix=side+"."+project+".",at=join(kept,prefix+name);
 mkdirSync(kept,{recursive:true});
 const listed=await compile({...request,listOnly:true}),globals=globalDigest(listed.output.split(/\r?\n/u).filter(line=>isAbsolute(line)&&existsSync(line)));
 const usable=(path:string):boolean=>existsSync(path)&&existsSync(path+".globals")&&readFileSync(path+".globals","utf8")===globals;
 const seed=[at,...readdirSync(kept).filter(entry=>entry.startsWith(prefix)&&!entry.endsWith(".part")&&!entry.endsWith(".globals")).map(entry=>join(kept,entry)).sort((left,right)=>statSync(right).mtimeMs-statSync(left).mtimeMs)].find(usable);
 rmSync(record,{force:true});
 if(seed!==undefined)copyFileSync(seed,record);
 const outcome=await compile({...request,includeProgram:true});
 if(outcome.status!==null&&existsSync(record)){rmSync(at+".globals",{force:true});copyFileSync(record,at+"."+process.pid+".part");renameSync(at+"."+process.pid+".part",at);writeFileSync(at+".globals",globals);}
 rmSync(record,{force:true});
 if(outcome.files!==undefined&&outcome.files.length>0)writeFileSync(record,JSON.stringify({fileNames:outcome.files}));
 return outcome;
}

/** 🧹️ Keeps the newest records up to `bytes` and removes the rest, so the store never grows past that. */
export function prune(store:string,bytes:number=KEPT_BYTES):number{
 const kept=join(store,"kept");
 if(!existsSync(kept))return 0;
 let held=0;
 for(const {path,size} of readdirSync(kept).map(entry=>{const path=join(kept,entry),stat=statSync(path);return {path,size:stat.size,at:stat.mtimeMs};}).sort((left,right)=>right.at-left.at)){
  if(held+size>bytes)rmSync(path,{force:true});else held+=size;
 }
 return held;
}
