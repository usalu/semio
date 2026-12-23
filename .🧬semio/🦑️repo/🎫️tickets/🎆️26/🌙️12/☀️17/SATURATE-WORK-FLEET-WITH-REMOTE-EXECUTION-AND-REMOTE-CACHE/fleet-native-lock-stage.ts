/** 🔒️ Stages the next group of stale workspace locks, resolved offline at this moment and without registry additions or upgrades. Usage, from the repository root: bun <this file> <new stage directory> <scratch directory> [size=20]. The list of stale locks is the live lock check, so it finds every one only once the lock-dependents rule has landed. */
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const [stage,scratch,sizeText="20"]=process.argv.slice(2) as string[],root=process.cwd(),size=Number(sizeText);
const load=(path:string)=>import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build",path)).href);
const {lockCheckV1}=await load("🚧️limits/🔒️lock/🟦️.ts"),{stageLockWorkspacesV1}=await load("🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts");
const run=(command:string[])=>Bun.spawnSync(command,{cwd:root,stdout:"pipe",stderr:"pipe"});
const manifests=run(["find",".","-name","node_modules","-prune","-o","-name","target","-prune","-o","-name",".cache","-prune","-o","-name",".🧬semio","-prune","-o","-name","Cargo.toml","-print"]).stdout.toString().trim().split("\n").map(path=>path.slice(2));
const parsed=new Map<string,unknown>(),toml=(source:string)=>parsed.get(source)??parsed.set(source,Bun.TOML.parse(source)).get(source);
const stale=[...stageLockWorkspacesV1(root,manifests)].filter(([directory,{members}]:any)=>directory!=="."&&lockCheckV1(root,members,{toml}).some((one:any)=>one.detail.lock===directory+"/Cargo.lock")).map(([directory]:any)=>directory as string);
const rank=(directory:string)=>directory.includes("/🏭️bridge/")?0:1;
stale.sort((a,b)=>rank(a)-rank(b)||(a<b?-1:1));
const registry=(text:string)=>new Set(text.split("[[package]]").filter(part=>/^source = "registry/mu.test(part)).map(part=>(/^name = "([^"]+)"/mu.exec(part)![1])+" "+(/^version = "([^"]+)"/mu.exec(part)![1])));
const staged:{path:string;text:string}[]=[],skipped:string[]=[];
for(const directory of stale){
 if(staged.length>=size)break;
 const path=directory+"/Cargo.lock",live=readFileSync(join(root,path),"utf8"),out=join(scratch!,createHash("sha256").update(directory).digest("hex").slice(0,16),"Cargo.lock");
 mkdirSync(join(out,".."),{recursive:true});writeFileSync(out,live);
 const update=run(["repo","cargo","--store=shared","--configuration=prototype","--","update","--workspace","--offline","--manifest-path",directory+"/Cargo.toml","--config",`resolver.lockfile-path=${JSON.stringify(out)}`]);
 const next=readFileSync(out,"utf8"),before=registry(live),added=[...registry(next)].filter(one=>!before.has(one));
 if(update.exitCode!==0||added.length||next===live||readFileSync(join(root,path),"utf8")!==live){skipped.push(`${directory}: ${update.exitCode?"offline resolution failed":added.length?added.length+" registry additions":next===live?"already current":"live moved"}`);continue;}
 staged.push({path,text:next});
}
if(staged.length){
 const checkout=run(["repo","land","checkout",stage!,...staged.map(one=>one.path)]);
 if(checkout.exitCode!==0){console.log(checkout.stdout.toString(),checkout.stderr.toString());process.exit(1);}
 for(const one of staged)writeFileSync(join(stage!,"tree",one.path),one.text);
}
console.log(JSON.stringify({stale:stale.length,staged:staged.length,skipped},null,1));
