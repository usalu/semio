import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {join,posix} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readJavascriptLockScopesV1} from "../🔒️lock-sync/🟦️.ts";

const protocol=schema.$defs.HunkProtocol.const,texts=schema.$defs.Texts.const as Readonly<Record<string,Readonly<Record<string,string>>>>,header=new RegExp(protocol.header,"u");
const fill=(template:string,values:Readonly<Record<string,string|number>>):string=>Object.entries(values).reduce((text,[key,value])=>text.replaceAll("{"+key+"}",String(value)),template);

/** 🩹️ The first hunk of a unified diff whose body disagrees with its header counts: the 1-based line of its header and the expected and found old and new line counts. */
export type PatchFlawV1=Readonly<{line:number;expected:Readonly<{old:number;new:number}>;found:Readonly<{old:number;new:number}>}>;

/** 🔬️ Checks the hunk header counts of a unified diff the way the installer does before it applies a patch, so a truncated or hand-edited patch is named with its exact line instead of surfacing as an installer failure. Returns the first flaw or `undefined`.
 * @see https://git-scm.com/docs/git-apply
 * @see ./🧪️tests/🟦️.ts */
export function javascriptDependencyPatchFlawV1(bytes:Uint8Array):PatchFlawV1|undefined{
 const lines=Buffer.from(bytes).toString("utf8").split("\n");if(lines.at(-1)==="")lines.pop();
 if(lines.length>protocol.maximumLines)return Object.freeze({line:protocol.maximumLines,expected:Object.freeze({old:0,new:0}),found:Object.freeze({old:lines.length,new:lines.length})});
 for(let index=0;index<lines.length;){
  const match=header.exec(lines[index]!);
  if(!match){index++;continue;}
  const expected=Object.freeze({old:match[2]===undefined?1:Number(match[2]),new:match[4]===undefined?1:Number(match[4])});
  let old=0,added=0,cursor=index+1;
  while(cursor<lines.length&&(old<expected.old||added<expected.new)){
   const line=lines[cursor]!,kind=line.slice(0,1);
   if(kind===protocol.noNewlineMarker){cursor++;continue;}
   if(kind===" "||line===""){old++;added++;}
   else if(kind==="-")old++;
   else if(kind==="+")added++;
   else break;
   cursor++;
  }
  while(cursor<lines.length&&lines[cursor]!.startsWith(protocol.noNewlineMarker))cursor++;
  if(old!==expected.old||added!==expected.new)return Object.freeze({line:index+1,expected,found:Object.freeze({old,new:added})});
  index=cursor;
 }
 return undefined;
}

const declaredPatchesV1=(root:string):readonly Readonly<{scope:string;path:string;file:string}>[]=>{
 const rows=new Map<string,Readonly<{scope:string;path:string;file:string}>>();
 for(const scope of readJavascriptLockScopesV1(root))for(const manifest of scope.manifests.values()){
  const declared=(manifest as {patchedDependencies?:unknown}|null)?.patchedDependencies;
  if(declared===null||typeof declared!=="object")continue;
  for(const value of Object.values(declared as Record<string,unknown>))if(typeof value==="string"){const path=posix.normalize(value.replaceAll("\\","/").normalize("NFC")),file=join(root,scope.scope,path);rows.set(file,Object.freeze({scope:scope.scope,path,file}));}
 }
 return Object.freeze([...rows.values()].sort((a,b)=>a.file<b.file?-1:a.file>b.file?1:0));
};

/** 🧾️ The checkout-relative files the patch check reads (every patch a dependency scope declares by `patchedDependencies`, sorted): a landing rechecks the patches only when one of them moved.
 * @see ./🧪️tests/🟦️.ts */
export function javascriptDependencyPatchInputFilesV1(root:string):readonly string[]{
 if(!existsSync(join(root,"package.json")))return Object.freeze([]);
 return Object.freeze([...new Set(declaredPatchesV1(root).map(row=>posix.join(row.scope,row.path)))].sort());
}

/** 📋️ The refusals of every declared patch of a checkout as text, one entry per flawed patch in `languages` (English first when both are asked), empty when every patch is present and intact: the check the worker install makes, read from the files alone, so `repo preflight` and `repo land` refuse in the author's session instead of in every worker's queue.
 * @see https://git-scm.com/docs/git-apply
 * @see ./🧪️tests/🟦️.ts */
export function javascriptDependencyPatchTextsV1(root:string,languages:readonly string[]=protocol.languages):readonly string[]{
 if(!existsSync(join(root,"package.json")))return Object.freeze([]);
 return Object.freeze(declaredPatchesV1(root).flatMap(row=>{
  const name=posix.join(row.scope,row.path),flaw=existsSync(row.file)?javascriptDependencyPatchFlawV1(readFileSync(row.file)):undefined;
  if(existsSync(row.file)&&!flaw)return[];
  const kind=flaw?"invalid":"missing",values={patch:name,scope:row.scope,line:flaw?.line??0,expectedOld:flaw?.expected.old??0,expectedNew:flaw?.expected.new??0,foundOld:flaw?.found.old??0,foundNew:flaw?.found.new??0};
  return[languages.map(language=>fill(texts[language]![kind]!,values)).join("\n")];
 }));
}

/** 🚫️ What the installer said about a staged patch it refused: the staged patch, the digest of its bytes and the installer's own words. */
export type PatchInstallFaultV1=Readonly<{patch:string;sha256:string;reason:string}>;

/** 🔎️ Recognizes the installer's refusal of a staged patch in its error output (`installerRefusalPatterns`) and names the patch by its staged path and content digest, so a patch that is well formed but does not apply is a typed refusal instead of an opaque installer failure; any other failure is not this refusal.
 * @see ./🧪️tests/🟦️.ts */
export function javascriptDependencyPatchInstallFaultV1(stderr:string,files:readonly Readonly<{path:string;bytes:Uint8Array}>[]):PatchInstallFaultV1|undefined{
 const reason=stderr.split("\n").map(line=>line.trim()).find(line=>protocol.installerRefusalPatterns.some(pattern=>line.includes(pattern)));
 if(reason===undefined)return undefined;
 const staged=new RegExp(protocol.stagedPatch,"u").exec(stderr),file=staged?files.find(row=>row.path.replaceAll("\\","/").endsWith("/"+staged[0])):undefined;
 return Object.freeze({patch:(staged?.[0]??"").slice(0,200),sha256:file?createHash("sha256").update(file.bytes).digest("hex"):"",reason:reason.slice(0,200)});
}
