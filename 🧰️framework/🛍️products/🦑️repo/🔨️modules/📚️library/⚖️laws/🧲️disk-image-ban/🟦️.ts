import {readdirSync,readFileSync} from "node:fs";
import {extname,join,relative,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const rules=schema.definitions.Rules.const,texts=schema.definitions.Texts.const;
const denied=rules.denied.map(row=>Object.freeze({id:row.id,pattern:new RegExp(row.pattern,"u")}));
const extensions=new Set<string>(rules.extensions),skipped=new Set<string>(rules.skippedDirectories),own=rules.selfDirectory.split("/").join(sep);

/** 🧲️ The authored rules of the disk image ban: scanned extensions, skipped directories and the denied patterns.
 * @see ./🧬️schema/🔣️.json */
export const DISK_IMAGE_BAN_RULES_V1=rules;
/** 🚫️ One banned mention: the file, its 1-based line and the id of the denied rule. */
export type DiskImageFindingV1=Readonly<{path:string;line:number;id:string}>;

/** 🔎️ The banned mentions of one text, in line order and rule order. */
export function diskImageFindingsV1(path:string,text:string):readonly DiskImageFindingV1[]{
 const found:DiskImageFindingV1[]=[];
 text.split("\n").forEach((line,index)=>{for(const rule of denied)if(rule.pattern.test(line))found.push({path,line:index+1,id:rule.id});});
 return found;
}

/** 🗂️ Scans every source below `root` for banned mentions, skipping vendored trees and the law itself. */
export function scanDiskImageBanV1(root:string):readonly DiskImageFindingV1[]{
 const found:DiskImageFindingV1[]=[],pending=[root];
 for(let directory=pending.pop();directory!==undefined;directory=pending.pop()){
  if(directory.endsWith(own))continue;
  for(const entry of readdirSync(directory,{withFileTypes:true})){
   const path=join(directory,entry.name);
   if(entry.isDirectory()){if(!skipped.has(entry.name))pending.push(path);}
   else if(entry.isFile()&&extensions.has(extname(entry.name)))found.push(...diskImageFindingsV1(relative(root,path),readFileSync(path,"utf8")));
  }
 }
 return found.sort((left,right)=>left.path.localeCompare(right.path)||left.line-right.line);
}

/** 📣️ The bilingual line of one finding. */
export const diskImageFindingTextV1=(finding:DiskImageFindingV1):string=>[texts.finding.en,texts.finding.de].map(text=>text.replace("{path}",finding.path).replace("{line}",String(finding.line)).replace("{id}",finding.id)).join(" / ");
