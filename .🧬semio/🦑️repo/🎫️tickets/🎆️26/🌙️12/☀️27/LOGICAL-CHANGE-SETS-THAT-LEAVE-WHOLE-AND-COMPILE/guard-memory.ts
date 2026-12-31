/** 📏️ Measures what the change guard holds, one part per bun process, read only against the real journals: `nice -n 19 bun guard-memory.ts <part> [stage name]`.
 * Parts: `empty`, `index` (the index reads the store once and is queried), `guard` (the same, keeping only the paths the guard can ask about; needs a stage), `nogit` (all but `.git/`, as the courier keeps; needs a stage), `parser` (`typescript` in this process), `apart` (the same parse in a child process), `resident` (guard modules, a parse and the index together; with a stage the parser apart and the guard's paths only), `digest` (a digest of `paths(0)`, `head` and `history` of every path), `facts` (a digest of the parser's answers).
 * `GUARD_MEMORY_STORE` names another store root: `digest` compares two processes only over the same journals, so it takes a clone (`cp -cpR` of the `segments` folder of every origin, which costs no space on APFS).
 * With a stage name the files of `~/.local/share/semio/<stage>/tree` are measured over live's (linked mirror in the temporary folder); without one, live's. Prints one JSON line. Ends itself above `GUARD_MEMORY_BOUND_MB` (default 1500). */
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,symlinkSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {dirname,join,relative,sep} from "node:path";

const LIVE=join(homedir(),"Documents","semio"),STORE=process.env.GUARD_MEMORY_STORE??"/Users/Shared/semio-store",NOW=1798700000000;
const MODULES="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";
const[part="empty",stage]=process.argv.slice(2);
const bound=Number(process.env.GUARD_MEMORY_BOUND_MB??1500);
let peak=0;
const sample=():number=>{const rss=process.memoryUsage().rss;if(rss>peak)peak=rss;if(rss>bound*2**20){console.error(`bound ${bound} MB passed`);process.exit(9);}return rss;};
const sampler=setInterval(sample,20);
const scratch:string[]=[];

function mirror(name:string):string{
 const tree=join(homedir(),".local","share","semio",name,"tree"),root=mkdtempSync(join(tmpdir(),"guard-memory-"));
 scratch.push(root);
 const files=(folder:string):string[]=>readdirSync(folder,{withFileTypes:true}).flatMap(entry=>entry.name.startsWith("._")?[]:entry.isDirectory()?files(join(folder,entry.name)):[join(folder,entry.name)]);
 const open=(folder:string):void=>{
  const at=join(root,folder);
  if(folder!=="."){open(dirname(folder));if(existsSync(at)&&!lstatSync(at).isSymbolicLink())return;rmSync(at,{force:true});}
  mkdirSync(at,{recursive:true});
  if(existsSync(join(LIVE,folder)))for(const entry of readdirSync(join(LIVE,folder)))if(!existsSync(join(at,entry)))symlinkSync(join(LIVE,folder,entry),join(at,entry));
 };
 for(const file of files(tree)){const path=relative(tree,file);open(dirname(path));rmSync(join(root,path),{force:true});Bun.spawnSync(["cp",file,join(root,path)]);}
 return root;
}
const root=stage===undefined?LIVE:mirror(stage);
const at=(path:string):string=>join(root,...`${MODULES}/${path}`.split("/"));
const load=<T>(path:string):Promise<T>=>import(at(path)) as Promise<T>;

type Index=typeof import("../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/📇️journal-index/🟦️.ts");
type Facts=typeof import("../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts");

async function index(guards:boolean|"git"=false){
 const{journalIndexV1}=await load<Index>("🧩️change-group/📇️journal-index/🟦️.ts");
 const excluded=guards==="git"?(path:string)=>path.startsWith(".git/"):guards?(await load<{excludedPathV1(path:string):boolean}>("🧩️missing-half/🟦️.ts")).excludedPathV1:undefined;
 const built=journalIndexV1(STORE,{horizonMs:34_560_000_000,...excluded===undefined?{}:{keeps:(path:string)=>!excluded(path)}}),cpu=process.cpuUsage(),started=performance.now(),read=await built.refresh();
 const used=process.cpuUsage(cpu);
 return{built,read,loadMs:Math.round(performance.now()-started),loadCpuMs:Math.round((used.user+used.system)/1000)};
}

const sources=():[string,string][]=>{
 const walk=(folder:string):string[]=>readdirSync(folder,{withFileTypes:true}).flatMap(entry=>entry.name.startsWith(".")||entry.name==="node_modules"?[]:entry.isDirectory()?walk(join(folder,entry.name)):/\.(?:ts|tsx|mts|mjs|js)$/u.test(entry.name)?[join(folder,entry.name)]:[]);
 return walk(join(LIVE,...`${MODULES}`.split("/"))).sort().map(file=>[relative(LIVE,file).split(sep).join("/"),readFileSync(file,"utf8")]);
};

async function parse(adapter:string,name:"typescriptFactsV1"|"typescriptFactsApartV1"){
 const facts=(await load<Record<string,Facts["typescriptFactsV1"]>>(adapter))[name]!,files=sources(),hash=createHash("sha256"),started=performance.now();
 for(const[path,text]of files)hash.update(JSON.stringify([path,facts.imports(path,text),facts.exports(path,text)]));
 return{files:files.length,parseMs:Math.round(performance.now()-started),sha256:hash.digest("hex")};
}

async function queried(guards:boolean|"git"){
 const{built,read,loadMs,loadCpuMs}=await index(guards),started=performance.now(),recent=built.paths(NOW-86_400_000);
 for(const path of recent.slice(0,2000))built.head(path);
 return{...read,loadMs,loadCpuMs,recent:recent.length,queryMs:Math.round(performance.now()-started),held:built};
}

const PARTS:Record<string,()=>Promise<object>>={
 empty:async()=>({}),
 index:()=>queried(false),
 guard:()=>queried(true),
 nogit:()=>queried("git"),
 parser:()=>parse("🧩️missing-half/🔌️adapters/🟦️.ts","typescriptFactsV1"),
 apart:()=>parse("🧩️missing-half/🔌️adapters/🧒️apart/🟦️.ts","typescriptFactsApartV1"),
 resident:async()=>{
  await load("🧩️change-group/🛡️guard/🟦️.ts");
  await load("🧩️change-group/🔌️adapters/🟦️.ts");
  const parsed=stage===undefined?await parse("🧩️missing-half/🔌️adapters/🟦️.ts","typescriptFactsV1"):await parse("🧩️missing-half/🔌️adapters/🧒️apart/🟦️.ts","typescriptFactsApartV1");
  const{built,read,loadMs}=await index(stage!==undefined);
  return{...read,loadMs,parsed:parsed.files,typescriptLoaded:Object.keys(require.cache).some(key=>/node_modules[\\/].*typescript[\\/]lib[\\/]typescript\.js/u.test(key)),held:built};
 },
 digest:async()=>{
  const{built,read,loadMs}=await index();
  const paths=built.paths(0),order=new Bun.CryptoHasher("sha256"),answers=new Bun.CryptoHasher("sha256"),batch=2000;
  for(let from=0;from<paths.length;from+=batch)order.update(paths.slice(from,from+batch).map(path=>`${path}\0`).join(""));
  const sorted=[...paths].sort();
  for(let from=0;from<sorted.length;from+=batch){
   answers.update(sorted.slice(from,from+batch).map(path=>`${JSON.stringify([path,built.head(path),built.history(path)])}\n`).join(""));
   sample();
   if(from%(batch*10)===0)Bun.gc(true);
  }
  return{...read,loadMs,paths:paths.length,order:order.digest("hex"),answers:answers.digest("hex")};
 },
 facts:()=>parse(stage===undefined?"🧩️missing-half/🔌️adapters/🟦️.ts":"🧩️missing-half/🔌️adapters/🧒️apart/🟦️.ts",stage===undefined?"typescriptFactsV1":"typescriptFactsApartV1")
};

const started=performance.now();
const{held,...found}=await PARTS[part]!() as {held?:unknown};
const ms=Math.round(performance.now()-started);
sample();
for(let turn=0;turn<3;turn++){Bun.gc(true);await Bun.sleep(400);}
const rest=sample(),footprint=process.platform==="darwin"?/Footprint: ([0-9.]+ [KMG]B)/u.exec(Bun.spawnSync(["/usr/bin/footprint",String(process.pid)]).stdout.toString())?.[1]:undefined;
clearInterval(sampler);
for(const folder of scratch)rmSync(folder,{recursive:true,force:true});
console.log(JSON.stringify({part,stage:stage??"live",peakMB:Math.round(peak/2**20),restMB:Math.round(rest/2**20),footprint,ms,...found,alive:held===undefined?undefined:true}));
process.exit(0);
