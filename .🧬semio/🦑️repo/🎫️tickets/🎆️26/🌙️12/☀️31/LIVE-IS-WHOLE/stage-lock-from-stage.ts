/** 🧪️ Runs `repo stage lock` as `stage-lock-completes-by-cargo-stage` has it, without installing it: the files of that stage are served at their live paths. From the checkout root: `bun --config=/dev/null <this file> <stage folder> [--also=<package>]... [--language en|de] [--json]`. It writes the locks into the stage folder given. Offline; index from `~/.cargo` and `.cache/f/lock-watch/fetched` only; a failing lock is named and the others are staged. */
import {plugin} from "bun";
import {existsSync,mkdirSync,readdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join,resolve} from "node:path";

const root=process.cwd(),tree=join(homedir(),".local/share/semio/stage-lock-completes-by-cargo-stage/tree"),work=join(root,".cache/f/lock-watch/stage-lock-run"),fresh=join(work,"new");
const files=new Map<string,string>();
const walk=(at:string):void=>{for(const entry of readdirSync(join(tree,at),{withFileTypes:true})){const path=at?at+"/"+entry.name:entry.name;if(entry.isDirectory())walk(path);else files.set(path,join(tree,path));}};
walk("");
const added=new Set([...files.keys()].filter(path=>!existsSync(join(root,path))));
const rewrite=(path:string,text:string):string=>text.replace(/(from\s+|import\()"(\.[^"]+)"/g,(all,head,spec)=>{
 const target=resolve(dirname(join(root,path)),spec).slice(root.length+1);
 return added.has(target)?`${head}"${join(fresh,target)}"`:added.has(path)?`${head}"${join(root,target)}"`:all;
});
rmSync(fresh,{recursive:true,force:true});
for(const path of added){mkdirSync(dirname(join(fresh,path)),{recursive:true});writeFileSync(join(fresh,path),rewrite(path,readFileSync(files.get(path)!,"utf8")));}
const replaced=new Map([...files].filter(([path])=>!added.has(path)).map(([path,file])=>[join(root,path),[path,file] as const]));
const escaped=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/g,"\\$&");
plugin({name:"stage",setup(build){
 build.onLoad({filter:new RegExp("("+[...replaced.keys()].map(escaped).join("|")+")$")},args=>{
  const [path,file]=replaced.get(args.path)!,text=readFileSync(file,"utf8");
  return path.endsWith(".json")?{contents:`export default ${text};`,loader:"js"}:{contents:rewrite(path,text),loader:"ts"};
 });
}});
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const {runStageCliV1}=await import(join(library,"📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts"));
const {lockCorrectionV1}=await import(join(library,"🤝️shared-worktree/🔀️lock-correction/🟦️.ts"));
const [stage,...rest]=process.argv.slice(2),also=rest.filter(word=>word.startsWith("--also=")).map(word=>word.slice(7)),options=rest.filter(word=>!word.startsWith("--also="));
const homes=[join(homedir(),".cargo"),join(root,".cache/f/lock-watch/fetched")];
process.exit(await runStageCliV1(root,["lock",resolve(stage!),...options.some(word=>word.startsWith("--language"))?[]:["--language=en"],...options],process.env,undefined,{directory:root,run:{names:also,partial:true,correction:(request:object)=>lockCorrectionV1({...request,homes,keep:work})}}));
