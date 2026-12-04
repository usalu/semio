import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const root=resolve(import.meta.dir,"../../../../../../.."),ticket=resolve(import.meta.dir),patch=readFileSync(resolve(ticket,"sourcing-cut-authority.draft.patch"),"utf8"),sections=patch.split(/^--- a\//mu).slice(1,4),files=new Map<string,string>();
for(const section of sections){
 const lines=section.split("\n"),path=resolve(root,lines[0]!),hunks=section.split(/^@@[^\n]*\n/mu).slice(1);let source=readFileSync(path,"utf8");
 for(const hunk of hunks){const lines=hunk.split("\n");while(lines.at(-1)==="")lines.pop();const before=lines.filter(line=>line.startsWith(" ")||line.startsWith("-")).map(line=>line.slice(1)).join("\n"),after=lines.filter(line=>line.startsWith(" ")||line.startsWith("+")).map(line=>line.slice(1)).join("\n");if(!before||!source.includes(before)||source.indexOf(before)!==source.lastIndexOf(before))throw Error("Candidate hunk does not uniquely match "+path);source=source.replace(before,after);}
 files.set(path,source);
}
const filter=new RegExp("^(?:"+[...files.keys()].map(path=>path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$");
Bun.plugin({name:"ticket-sourcing-cut-candidate",setup(build){build.onLoad({filter},({path})=>path.endsWith(".json")?{exports:{default:JSON.parse(files.get(path)!)},loader:"object"}:{contents:files.get(path)!,loader:"ts"});}});
