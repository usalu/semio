import {afterAll,expect,test} from "bun:test";
import {spawn} from "node:child_process";
import {lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {cloneTreeV1} from "../../🟦️.ts";

const FOLDERS=80,FILES=200,FLAT_FILES=4000,GAP_MILLISECONDS=1000;
const mac=test.if(process.platform==="darwin"),stop=new AbortController(),cancel=()=>stop.abort();
process.once("SIGINT",cancel);process.once("SIGTERM",cancel);
const directory=realpathSync(mkdtempSync(join(tmpdir(),"tree-volume-")));
const breathe=():Promise<void>=>new Promise(done=>setTimeout(done,20));
async function clear(folder:string):Promise<void>{
 for(const name of readdirSync(folder)){
  const path=join(folder,name);
  if(lstatSync(path).isDirectory()){await clear(path);await breathe();}
  rmSync(path,{recursive:true,force:true});
 }
}
afterAll(async()=>{process.off("SIGINT",cancel);process.off("SIGTERM",cancel);await clear(directory);rmSync(directory,{recursive:true,force:true});},600000);

async function plant():Promise<string>{
 const source=join(directory,"source");
 for(let folder=0;folder<FOLDERS;folder++){
  stop.signal.throwIfAborted();
  mkdirSync(join(source,String(folder)),{recursive:true});
  for(let file=0;file<FILES;file++)writeFileSync(join(source,String(folder),String(file)),"x".repeat(3000));
  await breathe();
 }
 mkdirSync(join(source,"flat"));
 for(let file=0;file<FLAT_FILES;file++){
  writeFileSync(join(source,"flat",String(file)),"x".repeat(3000));
  if(file%FILES===0){stop.signal.throwIfAborted();await breathe();}
 }
 return source;
}
let planted:Promise<string>|undefined;
const source=():Promise<string>=>planted??=plant();

async function longestGap(work:()=>Promise<void>):Promise<number>{
 const writer=spawn(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),join(directory,"small")],{stdio:["pipe","pipe","inherit"]});
 let said="";writer.stdout.on("data",chunk=>said+=chunk);
 const ended=new Promise(done=>writer.once("close",done));
 try{await new Promise(done=>setTimeout(done,500));await work();await new Promise(done=>setTimeout(done,300));}finally{writer.stdin.end();await ended;}
 return Number(said.trim().split("\n").at(-1));
}

mac("a small write every 100 ms is never held up for a second beside a copy of 20,000 files",async()=>{
 const from=await source(),target=join(directory,"target");
 const quiet=await longestGap(()=>new Promise(done=>setTimeout(done,3000)));
 let taken=false;
 const beside=await longestGap(async()=>{taken=await cloneTreeV1(from,target,stop.signal);});
 console.log(`longest gap ${beside} ms beside the copy, ${quiet} ms without it`);
 expect(taken).toBe(true);
 expect(readdirSync(target).reduce((sum,name)=>sum+readdirSync(join(target,name)).length,0)).toBe(FOLDERS*FILES+FLAT_FILES);
 expect(beside).toBeLessThan(GAP_MILLISECONDS);
},900000);

mac("a cancelled copy of a large folder ends early and leaves no target",async()=>{
 const from=await source(),target=join(directory,"cancelled"),abort=new AbortController(),timer=setTimeout(()=>abort.abort(),50);
 try{
  expect(await cloneTreeV1(from,target,abort.signal)).toBe(false);
  expect(lstatSync(target,{throwIfNoEntry:false})).toBeUndefined();
 }finally{clearTimeout(timer);}
},900000);

mac("a link that is asked to be cloned stays a link",async()=>{
 mkdirSync(join(directory,"held"),{recursive:true});writeFileSync(join(directory,"held","inner"),"x");symlinkSync("held",join(directory,"link"));
 expect(await cloneTreeV1(join(directory,"link"),join(directory,"copy"))).toBe(true);
 expect(lstatSync(join(directory,"copy")).isSymbolicLink()).toBe(true);
 expect(readlinkSync(join(directory,"copy"))).toBe("held");
});
