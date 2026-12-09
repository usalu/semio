import {existsSync,readFileSync} from "node:fs";
import {isAbsolute,relative,resolve} from "node:path";
import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import {journalMachineV1,journalSettleV1} from "../../📜️change-journal/🟦️.ts";
import {readRustPolicyV1,rustClosureV1,rustCrateOfPathV1,rustDirectDependentsV1,rustGraphV1,type RustGraphV1,type RustSourcePortV1} from "../🟦️.ts";
import {rustSourcePortV1} from "../🚦️gate/🟦️.ts";
import {rustCrateFilesV1,rustHeldLinesV1,rustHeldReadV1,rustInterfaceDigestV1,rustSharedV1} from "../🛡️guard/🟦️.ts";
import {rustMentionsV1,rustSurfaceV1} from "../🔭️surface/🟦️.ts";
import {rustTextV1} from "../📖️texts/🟦️.ts";

/** 🔌️ The seams of the command; tests replace them. */
export type RustChangeCommandPortsV1=Readonly<{graph?:RustGraphV1;source?:RustSourcePortV1;now?:()=>number;store?:string}>;

const rules=readRustPolicyV1();

/** 🔭️ Runs `repo affected --dependents <crate|file> [--direct] [--limit N] [--json]` (also `repo fleet broken dependents ...`) and `repo fleet broken held`. A crate lists the crates that depend on it (distance, name, folder), its interface digest and whether it is shared; a file names the crate and, for each public name of the file, the direct dependents that mention it, so the blast radius of an edit shows before it is written. `held` lists the held and refused changes of the fleet with author, crate and the first crate that broke. Exit 0 answered, 1 unknown target or no machine, 2 usage. */
export async function runRustChangeCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void,ports:RustChangeCommandPortsV1={}):Promise<number>{
 const language=resolveLanguageV1(["en","de"] as const,args,environment).language,rest=args.filter((argument,at,all)=>argument!=="--language"&&!argument.startsWith("--language=")&&all[at-1]!=="--language");
 const text=(key:Parameters<typeof rustTextV1>[1],values:Record<string,string|number>={})=>rustTextV1(language,key,values);
 const json=rest.includes("--json"),direct=rest.includes("--direct"),limitAt=rest.indexOf("--limit"),limit=limitAt<0?rules.affected.maximumListed:Number(rest[limitAt+1]);
 const words=rest.filter((argument,at)=>!argument.startsWith("--")&&rest[at-1]!=="--limit"&&rest[at-1]!=="--dependents");
 const verb=words[0]==="held"?"held":rest.includes("--dependents")||words[0]==="dependents"?"dependents":undefined;
 if(verb===undefined||!Number.isInteger(limit)||limit<1){write(text("usage"));return 2;}
 if(verb==="held"){
  const skipped=ports.store===undefined?await journalSettleV1(root,environment):undefined;
  if(skipped!==undefined)write(skipped[language]);
  const store=ports.store??journalMachineV1(root,environment)?.store;
  if(store===undefined){write(text("held.none"));return 1;}
  const now=(ports.now??Date.now)(),records=rustHeldReadV1(store,now);
  for(const line of json?[JSON.stringify(records)]:rustHeldLinesV1(records,now,language))write(line);
  return 0;
 }
 const target=(rest.includes("--dependents")?rest[rest.indexOf("--dependents")+1]:words[1])??"";
 if(target===""||target.startsWith("--")){write(text("usage"));return 2;}
 const graph=ports.graph??rustGraphV1(root),relativePath=isAbsolute(target)?relative(root,target).split("\\").join("/"):target.split("\\").join("/");
 const owner=graph.directories.has(target)?{crate:target,dir:graph.directories.get(target)!}:graph.byDirectory.has(relativePath)?{crate:graph.byDirectory.get(relativePath)!,dir:relativePath}:rustCrateOfPathV1(relativePath,graph);
 if(owner===undefined){write(text("unknown",{target}));return 1;}
 const closure=rustClosureV1(graph,[owner.crate]),rows=direct?closure.filter(row=>row.depth===1):closure,directCount=rustDirectDependentsV1(graph,owner.crate).length;
 const digest=rustInterfaceDigestV1(rustCrateFilesV1(root,owner.dir,graph)).slice(0,16),shared=rustSharedV1(graph,owner.crate);
 const isFile=owner.crate!==target&&existsSync(resolve(root,relativePath))&&relativePath.endsWith(rules.rustExtension);
 const callers:{name:string;crates:string[]}[]=[];
 if(isFile){
  const source=ports.source??rustSourcePortV1(root,graph),names=[...new Set(rustSurfaceV1(readFileSync(resolve(root,relativePath),"utf8")).items.filter(item=>item.exposed).flatMap(item=>[item.name,...item.members]))].sort().slice(0,40),users=rustDirectDependentsV1(graph,owner.crate);
  for(const name of names){const set=new Set([name]);callers.push({name,crates:users.filter(user=>rustMentionsV1(source.text(user),set).size>0)});}
 }
 if(json){write(JSON.stringify({crate:owner.crate,directDependents:directCount,total:closure.length,digest,shared,dependents:rows.slice(0,limit),...isFile?{callers}:{}}));return 0;}
 write(text("dependents.head",{crate:owner.crate,direct:directCount,total:closure.length,digest}));
 if(shared)write(text("dependents.shared",{crate:owner.crate}));
 if(isFile){
  write(text("file.head",{file:relativePath,crate:owner.crate}));
  if(!callers.length)write(text("file.none"));
  for(const row of callers)write(text("file.item",{name:row.name,count:row.crates.length,crates:row.crates.slice(0,5).join(", ")+(row.crates.length>5?", ...":"")}));
  return 0;
 }
 for(const row of rows.slice(0,limit))write(text("dependents.row",{depth:row.depth,crate:row.crate,dir:graph.directories.get(row.crate)??""}));
 if(rows.length>limit)write(text("dependents.more",{count:rows.length-limit}));
 return 0;
}
