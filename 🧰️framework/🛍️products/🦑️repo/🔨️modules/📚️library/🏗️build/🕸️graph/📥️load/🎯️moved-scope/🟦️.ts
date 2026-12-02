import {readdirSync} from "node:fs";
import {sourceTreeFilterV1} from "../../../👁️observation/📂️source-names/🟨️.mjs";
import {createPathRowMatcherV1,type MovedScopeV1} from "../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {graphMemberPredicateV1} from "../../📁️workspace/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🗒️ One entry of a directory listing: its name and its type (`d` directory, `l` link, `f` file, `o` other). */
export type ListedEntryV1={readonly name:string;readonly type:"d"|"l"|"f"|"o"};

type ScopePortsV1={readonly member:(path:string)=>boolean;readonly list?:(directory:string)=>readonly ListedEntryV1[];readonly globalSuffixes?:readonly string[]};

const SCOPE_V1=schema.$defs.Scope.const,listFilesystemV1=(directory:string):readonly ListedEntryV1[]=>readdirSync(directory,{withFileTypes:true}).map(entry=>({name:entry.name,type:entry.isDirectory()?"d":entry.isSymbolicLink()?"l":entry.isFile()?"f":"o"}));

/** 🎯️ The finest invalidation scope of moved paths: the signature of a listing is its member entries by name and type (the directories and links, and the files the build policy names as graph members, after the source tree filter), never a time stamp, so a `.gitignore` written at the root or a lock file added next to a manifest moves no listing; a listing nobody observed is changed (a doubt forgets). `observe` records the signature of a listing the owners read (once per `advance`, which the pass boundary calls), `changed` compares the listing now with it.
 * @see ./🧪️tests/🟦️.ts
 * @see ../../📁️workspace/🟦️.ts `graphMemberPredicateV1` */
export function createMovedScopeV1(ports:ScopePortsV1):MovedScopeV1{
  const list=ports.list??listFilesystemV1,suffixes=ports.globalSuffixes??SCOPE_V1.globalSuffixes,signatures=new Map<string,string>(),epochs=new Map<string,number>();let epoch=0;
  const signature=(directory:string):string=>{
    try{
      const kept=sourceTreeFilterV1(list(directory),entry=>entry.name,entry=>entry.type==="d"||entry.type==="l");
      return kept.filter(entry=>entry.type==="d"||entry.type==="l"||ports.member(directory+"/"+entry.name)).map(entry=>entry.name+"\0"+entry.type).sort().join("\n");
    }catch(error){return"!"+((error as NodeJS.ErrnoException).code??"EUNKNOWN");}
  };
  return Object.freeze({
    global:(path:string)=>{const normal=path.replaceAll("\\","/");return suffixes.some(suffix=>normal.endsWith(suffix));},
    listing:Object.freeze({
      observe(directory:string):void{if(epochs.get(directory)===epoch)return;signatures.set(directory,signature(directory));epochs.set(directory,epoch);},
      changed(directory:string):boolean{const before=signatures.get(directory);return before===undefined||before!==signature(directory);},
      advance():void{epoch++;},
    }),
  });
}

let processScopeV1:MovedScopeV1|undefined;

/** 🎯️ The scope of this process, shared by every forgetter of one read (the taken memo, the owner facts memo, the persisted forgotten paths), so that one listing is judged by one signature. */
export function movedScopeV1():MovedScopeV1{return processScopeV1??=createMovedScopeV1({member:graphMemberPredicateV1()});}

/** 🧭️ The row rule of the finest invalidation for the owner facts memo: the rule of the taken memo over the scope of this process.
 * @see ../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs `createPathRowMatcherV1` */
export function movedRowRuleV1(paths:readonly string[]):(row:{kind:string;path:string})=>boolean{return createPathRowMatcherV1(paths,movedScopeV1());}
