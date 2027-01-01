/** 🔑️ Which shared closures of the project records hold files of a stage: resolves every shared closure group of the providers project (among them `cargo-command` and `native-toolchain`, the command inputs of every Rust record) on LIVE's text, by reading only and without a graph read, and lists for each changed, new or deleted path of each stage the groups that hold it. A path no group reaches cannot change a group, whatever its text; for a path that IS in a group the reading stops there (its new imports are not followed). A new path is asked by its name: a reached file that looks for it today is not noticed. usage, from the checkout root, with the rows of live-setting.ts in the environment: bun shared-closures-of-a-stage.ts <stage name>... [--groups] [--list <group>] */
import {existsSync,readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join,relative,resolve} from "node:path";
const root=process.cwd(),library=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",started=performance.now();
const args=process.argv.slice(2),at=args.indexOf("--list"),list=at<0?undefined:args[at+1],stages=args.filter((value,index)=>value!=="--groups"&&(at<0||index!==at&&index!==at+1));
const inference=await import(library+"/🏗️build/🕸️graph/📥️inference/🟨️.mjs") as any;await inference.libraryBootstrap;
const observation=await import(library+"/🏗️build/👁️observation/🟨️.mjs") as any,scripts=await import(library+"/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs") as any;
const groups=await observation.observeInferenceSnapshotV1(async()=>new Map<string,unknown[]>(await scripts.closureApiV1(inference.createScriptInputCache({workspaceRoot:root}),root).sharedClosureGroups(relative(root,resolve(library,"🏃️process/🔌️providers")),"🔣️.json"))) as Map<string,unknown[]>;
const files=new Map([...groups].map(([name,items])=>[name,new Set(items.filter((item):item is string=>typeof item==="string"&&item.startsWith("{workspaceRoot}/")).map(item=>item.slice(16)))]));
const use=process.cpuUsage();console.log("resolved",files.size,"groups in",((performance.now()-started)/1000).toFixed(0),"s, cpu",((use.user+use.system)/1e6).toFixed(0),"s, peak",Math.round(process.resourceUsage().maxRSS/1024),"MB");
if(args.includes("--groups"))for(const[name,held]of files)console.log("  ",String(held.size).padStart(6),name);
const rust=["toolClosure:cargo-command:native","toolClosure:native-toolchain:native"];for(const name of rust)if(!files.has(name))throw Error("no such group any more: "+name);
const owners=(JSON.parse(readFileSync(root+"/📋️build-owners.json","utf8")) as {owners:{manifest:string}[]}).owners,crates=owners.filter(row=>row.manifest.endsWith("Cargo.toml")).length;
if(list!==undefined)for(const path of files.get(list)??[])console.log(path);
for(const name of stages){
 const stage=JSON.parse(readFileSync(join(homedir(),".local/share/semio",name,"stage.json"),"utf8")) as {bases:Record<string,string|null>;deletes?:string[]},paths=[...new Set([...Object.keys(stage.bases),...stage.deletes??[]])];let hits=0,all=false;
 console.log("stage",name,paths.length,"paths");
 for(const path of paths){const held=[...files].filter(([,set])=>set.has(path)).map(([group])=>group);if(held.length){hits++;all||=held.some(group=>rust.includes(group));console.log("   in",held.length,"of",files.size,"groups"+(held.some(group=>rust.includes(group))?", the Rust command inputs among them":""),"<-",path.slice(-90));}}
 console.log("  ",hits===0?"none of its paths is in a shared closure":hits+" of its paths are in shared closures"+(all?": the command inputs that all "+crates+" Rust projects of "+owners.length+" refer to change (whether their stored records fall with them is not said here)":""));
}
process.exit(0);
