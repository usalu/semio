import{clippedTextV1,renderBoundedMessageV1}from"../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};
import resilienceSchema from "../../🛡️resilience/🧬️schema/🔣️.json" with {type:"json"};
const FINDING_TEXT_MAXIMUM:number=resilienceSchema.definitions.Finding.properties.en.maxLength;

/** 📐️ The numbers of the module hold, read from the schema that the Rust implementation reads too. */
export type ModuleHoldPolicyV1=Readonly<{holdMilliseconds:number;maximumBytes:number;warmFiles:number;warmVisits:number;findingMilliseconds:number;findingLimit:number;extensions:readonly string[]}>;
export const MODULE_HOLD_POLICY_V1:ModuleHoldPolicyV1=Object.freeze(schema.definitions.Policy.const);

/** 📦️ What a module declares: the names it exports (sorted), whether that set is open (a `export *` or a destructured export) and the specifiers it imports with the names it takes from each. */
export type ModuleImportV1=Readonly<{spec:string;names:readonly string[]}>;
export type ModuleFactsV1=Readonly<{exports:readonly string[];open:boolean;imports:readonly ModuleImportV1[]}>;
export type ModuleReasonV1="consistent"|"lost-export"|"missing-import"|"deleted-module"|"syntax-error";
export type ModuleDecisionV1=Readonly<{action:"pass"|"hold"|"force";reason:ModuleReasonV1;detail:string|null;importer:string|null;released:boolean}>;
export type ModuleFindingV1=Readonly<{version:1;kind:"module-inconsistent";origin:string;reason:ModuleReasonV1;count:number;sinceMs:number;sample:readonly string[];en:string;de:string}>;

type Token=Readonly<{kind:"word"|"string"|"punct";text:string}>;
const identifier=(code:number):boolean=>code>127||code===36||code===95||(code>=48&&code<=57)||(code>=65&&code<=90)||(code>=97&&code<=122);

/** ✂️ Cuts a source into words, string literals (templates are blanked) and single punctuation characters; comments and white space vanish. */
function tokenize(source:string):Token[]{
 const out:Token[]=[],size=source.length;
 let at=0;
 while(at<size){
  const char=source[at]!,code=source.charCodeAt(at);
  if(char==="/"&&source[at+1]==="/"){while(at<size&&source[at]!=="\n")at++;continue;}
  if(char==="/"&&source[at+1]==="*"){const end=source.indexOf("*/",at+2);at=end<0?size:end+2;continue;}
  if(char==="\""||char==="'"){
   let cursor=at+1,text="";
   while(cursor<size&&source[cursor]!==char&&source[cursor]!=="\n"){if(source[cursor]==="\\"){cursor+=2;continue;}text+=source[cursor];cursor++;}
   at=cursor+1;out.push({kind:"string",text});continue;
  }
  if(char==="`"){let cursor=at+1;while(cursor<size&&source[cursor]!=="`"){if(source[cursor]==="\\")cursor++;cursor++;}at=cursor+1;out.push({kind:"string",text:""});continue;}
  if(identifier(code)){let cursor=at+1;while(cursor<size&&identifier(source.charCodeAt(cursor)))cursor++;out.push({kind:"word",text:source.slice(at,cursor)});at=cursor;continue;}
  if(char===" "||char==="\t"||char==="\n"||char==="\r"){at++;continue;}
  out.push({kind:"punct",text:char});at++;
 }
 return out;
}

/** 🔬️ Reads the exports and the imports of a module source; a statement it does not understand adds nothing, so the facts only under-report. */
export function parseModuleV1(source:string):ModuleFactsV1{
 const tokens=tokenize(source),exports=new Set<string>(),imports:ModuleImportV1[]=[];
 let open=false;
 const word=(index:number,text?:string):boolean=>tokens[index]?.kind==="word"&&(text===undefined||tokens[index]!.text===text);
 const punct=(index:number,text:string):boolean=>tokens[index]?.kind==="punct"&&tokens[index]!.text===text;
 const string=(index:number):boolean=>tokens[index]?.kind==="string";
 const named=(from:number):{names:{original:string;exported:string}[];next:number}=>{
  const names:{original:string;exported:string}[]=[];
  let at=from+1;
  while(at<tokens.length&&!punct(at,"}")){
   if(punct(at,",")){at++;continue;}
   if(word(at,"type")&&(word(at+1)||string(at+1))&&!word(at+1,"as")){at++;}
   if(!(word(at)||string(at))){at++;continue;}
   const original=tokens[at]!.text;
   at++;
   let exported=original;
   if(word(at,"as")&&(word(at+1)||string(at+1))){exported=tokens[at+1]!.text;at+=2;}
   names.push({original,exported});
  }
  return {names,next:at+1};
 };
 for(let index=0;index<tokens.length;index++){
  if(word(index,"import")){
   if(punct(index+1,"(")||punct(index+1,"."))continue;
   if(string(index+1)){imports.push({spec:tokens[index+1]!.text,names:[]});index++;continue;}
   let at=index+1;
   const taken:string[]=[];
   if(word(at,"type")&&!word(at+1,"from")&&!punct(at+1,","))at++;
   if(word(at)&&!(word(at,"from")&&string(at+1))){taken.push("default");at++;if(punct(at,","))at++;}
   if(punct(at,"*")){at+=3;}
   else if(punct(at,"{")){const list=named(at);for(const item of list.names)taken.push(item.original);at=list.next;}
   if(word(at,"from")&&string(at+1)){imports.push({spec:tokens[at+1]!.text,names:taken});index=at+1;}
   continue;
  }
  if(!word(index,"export"))continue;
  let at=index+1;
  if(word(at,"default")){exports.add("default");continue;}
  if(punct(at,"*")){
   at++;
   if(word(at,"as")&&(word(at+1)||string(at+1))){exports.add(tokens[at+1]!.text);at+=2;}else open=true;
   if(word(at,"from")&&string(at+1)){imports.push({spec:tokens[at+1]!.text,names:[]});index=at+1;}
   continue;
  }
  if(word(at,"type")&&punct(at+1,"{"))at++;
  if(punct(at,"{")){
   const list=named(at);
   for(const item of list.names)exports.add(item.exported);
   at=list.next;
   if(word(at,"from")&&string(at+1)){imports.push({spec:tokens[at+1]!.text,names:list.names.map(item=>item.original)});index=at+1;}
   continue;
  }
  while(word(at,"declare")||word(at,"async")||word(at,"abstract"))at++;
  if(word(at,"const")&&word(at+1,"enum"))at++;
  if(word(at,"function")){at++;if(punct(at,"*"))at++;if(word(at))exports.add(tokens[at]!.text);continue;}
  if(word(at,"class")||word(at,"interface")||word(at,"type")||word(at,"enum")||word(at,"namespace")||word(at,"module")){at++;if(word(at))exports.add(tokens[at]!.text);continue;}
  if(word(at,"const")||word(at,"let")||word(at,"var")){at++;if(punct(at,"{")||punct(at,"["))open=true;else if(word(at))exports.add(tokens[at]!.text);}
 }
 return {exports:[...exports].sort(),open,imports};
}

const KNOWN_EXTENSIONS_V1=[".ts",".tsx",".mts",".cts",".js",".jsx",".mjs",".cjs",".json"];
const SWAPS_V1:Readonly<Record<string,readonly string[]>>={".js":[".ts",".tsx"],".jsx":[".tsx"],".mjs":[".mts"],".cjs":[".cts"]};

/** 🧭️ The tree paths a relative import specifier of `importer` may mean: the spelled path, its TypeScript twin for a JavaScript spelling, and the usual extensions and index files for a bare one. Bare package specifiers have none. */
export function moduleCandidatesV1(importer:string,spec:string):readonly string[]{
 if(!(spec==="."||spec===".."||spec.startsWith("./")||spec.startsWith("../")))return [];
 const parts=importer.split("/");
 parts.pop();
 for(const segment of spec.split("/")){
  if(segment===""||segment===".")continue;
  if(segment===".."){if(parts.length===0)return [];parts.pop();}else parts.push(segment);
 }
 const base=parts.join("/");
 if(base==="")return [];
 const dot=base.lastIndexOf("."),slash=base.lastIndexOf("/"),extension=dot>slash?base.slice(dot):"",out=[base];
 const swaps=SWAPS_V1[extension];
 if(swaps!==undefined)for(const swap of swaps)out.push(base.slice(0,dot)+swap);
 else if(!KNOWN_EXTENSIONS_V1.includes(extension)){for(const suffix of [".ts",".tsx",".mts",".js",".mjs",".json","/index.ts","/index.js"])out.push(base+suffix);}
 return out;
}

/** 🧾️ Tells whether a path is a module the hold reads: an extension of the policy and a size below the bound. */
export function moduleEligibleV1(path:string,bytes:number,policy:ModuleHoldPolicyV1=MODULE_HOLD_POLICY_V1):boolean{
 if(bytes>policy.maximumBytes||path.includes("node_modules/")||path.startsWith(".cache/")||path.startsWith(".git/"))return false;
 return policy.extensions.some(extension=>path.endsWith(extension));
}

/** 🗂️ The incremental export and import index: what every module exported when it was last published, and which module imports which names from which target. Updating one module costs the size of that module only. */
export class ModuleIndexV1{
 readonly baseline=new Map<string,readonly string[]>();
 private readonly specs=new Map<string,ReadonlySet<string>>();
 readonly imports=new Map<string,readonly ModuleImportV1[]>();
 private readonly reverse=new Map<string,Map<string,Set<string>>>();
 private readonly keys=new Map<string,readonly string[]>();

 /** 👁️ Records the imports of the current disk content of a module, replacing its earlier ones. */
 observe(path:string,facts:ModuleFactsV1):void{
  for(const key of this.keys.get(path)??[]){const row=this.reverse.get(key);row?.delete(path);if(row!==undefined&&row.size===0)this.reverse.delete(key);}
  const keys:string[]=[];
  for(const item of facts.imports){
   for(const candidate of moduleCandidatesV1(path,item.spec)){
    let row=this.reverse.get(candidate);
    if(row===undefined){row=new Map();this.reverse.set(candidate,row);}
    let names=row.get(path);
    if(names===undefined){names=new Set();row.set(path,names);keys.push(candidate);}
    for(const name of item.names)names.add(name);
   }
  }
  this.imports.set(path,facts.imports);
  this.keys.set(path,keys);
 }

 /** 📌️ Remembers the exports of the published content of a module. */
 commit(path:string,facts:ModuleFactsV1):void{this.baseline.set(path,facts.exports);this.specs.set(path,new Set(facts.imports.map(item=>item.spec)));}

 /** 🔎️ Every path whose existence the judgement of `path` asks for: its relative import targets and the modules that import it. */
 probes(path:string,facts:ModuleFactsV1):readonly string[]{
  const wanted=new Set<string>();
  for(const item of facts.imports)for(const candidate of moduleCandidatesV1(path,item.spec))wanted.add(candidate);
  for(const importer of this.reverse.get(path)?.keys()??[])wanted.add(importer);
  return [...wanted];
 }

 /** 🔎️ The importer with the smallest path that still exists and imports `path`, or null. */
 liveImporter(path:string,exists:(path:string)=>boolean):string|null{
  const row=this.reverse.get(path);
  return row===undefined?null:[...row.keys()].filter(from=>from!==path&&exists(from)).sort()[0]??null;
 }

 /** 🕳️ Forgets what a deleted module exported and imported. */
 forget(path:string):void{this.baseline.delete(path);this.specs.delete(path);this.observe(path,{exports:[],open:false,imports:[]});}

 /** ⚖️ Judges the new content of a module against what was published and what the tree imports: first a lost export that a live importer still takes, then a relative import that resolves to nothing and was not already part of the published content (a long-broken import is not this edit's fault). */
 judge(path:string,facts:ModuleFactsV1,exists:(path:string)=>boolean):Readonly<{reason:ModuleReasonV1;detail:string|null;importer:string|null}>{
  const before=this.baseline.get(path),row=this.reverse.get(path);
  if(before!==undefined&&!facts.open&&row!==undefined){
   const kept=new Set(facts.exports);
   for(const name of before){
    if(kept.has(name))continue;
    const importer=[...row.entries()].filter(([from,names])=>from!==path&&names.has(name)&&exists(from)).map(([from])=>from).sort()[0];
    if(importer!==undefined)return {reason:"lost-export",detail:name,importer};
   }
  }
  const known=this.specs.get(path);
  for(const item of facts.imports){
   if(known?.has(item.spec)===true)continue;
   const candidates=moduleCandidatesV1(path,item.spec);
   if(candidates.length>0&&!candidates.some(exists))return {reason:"missing-import",detail:item.spec,importer:null};
  }
  return {reason:"consistent",detail:null,importer:null};
 }
}


/** 🔤️ The kinds of file whose syntax the hold checks before it publishes them. */
export type SyntaxFamilyV1="script"|"rust"|"json";

/** 🧬️ The syntax family of a path (script extensions of the policy, `.rs`, `.json`), or undefined for a file that is not checked. */
export function syntaxFamilyV1(path:string,policy:ModuleHoldPolicyV1=MODULE_HOLD_POLICY_V1):SyntaxFamilyV1|undefined{
 if(policy.extensions.some(extension=>path.endsWith(extension)))return "script";
 if(path.endsWith(".rs"))return "rust";
 if(path.endsWith(".json"))return "json";
 return undefined;
}

/** 🧾️ Tells whether a path is read for its syntax: a family and a size below the bound. */
export function syntaxEligibleV1(path:string,bytes:number,policy:ModuleHoldPolicyV1=MODULE_HOLD_POLICY_V1):boolean{
 if(bytes>policy.maximumBytes||path.includes("node_modules/")||path.startsWith(".cache/")||path.startsWith(".git/"))return false;
 return syntaxFamilyV1(path,policy)!==undefined;
}

type Frame={c:string;line:number;col:number;tl:number;tc:number};
const CLOSER_V1:Readonly<Record<string,string>>={"(":")","[":"]","{":"}"};
const REGEX_AFTER_WORD_V1=new Set(["return","typeof","case","in","of","delete","void","throw","new","else","do","yield","await"]);
const REGEX_AFTER_CHAR_V1="(,=:[&|?{};+-*%<>~^";
const wordChar=(code:number):boolean=>code>127||code===36||code===95||(code>=48&&code<=57)||(code>=65&&code<=90)||(code>=97&&code<=122);
const wordStart=(code:number):boolean=>code>127||code===36||code===95||(code>=65&&code<=90)||(code>=97&&code<=122);

/** 🔎️ Scans TypeScript or JavaScript for what breaks every parser downstream: an unterminated string, template or block comment, and a bracket that is never closed, never opened or closed by the wrong kind. Regular expressions, template substitutions and comments are skipped; the message is `kind[ delimiter] at line:column` (1-based, code points). */
function scanScriptV1(text:string):string|null{
 const n=text.length,stack:Frame[]=[];
 let i=0,line=1,col=1,prev="",prev2="",word="";
 const mark=(c:string,w:string):void=>{prev2=prev;prev=c;word=w;};
 const step=():void=>{const code=text.charCodeAt(i);if(code===10){line++;col=1;i++;return;}if(code>=0xD800&&code<=0xDBFF&&i+1<n)i+=2;else i++;col++;};
 const template=(startLine:number,startCol:number):string|null=>{
  while(i<n){
   const ch=text[i]!;
   if(ch==="\\"){step();if(i<n)step();continue;}
   if(ch==="`"){step();return null;}
   if(ch==="$"&&text[i+1]==="{"){stack.push({c:"T",line,col,tl:startLine,tc:startCol});step();step();return null;}
   step();
  }
  return `unterminated-string at ${startLine}:${startCol}`;
 };
 while(i<n){
  const ch=text[i]!,code=text.charCodeAt(i);
  if(ch==="/"&&text[i+1]==="/"){while(i<n&&text[i]!=="\n")step();continue;}
  if(ch==="/"&&text[i+1]==="*"){
   const startLine=line,startCol=col;
   step();step();
   let closed=false;
   while(i<n){if(text[i]==="*"&&text[i+1]==="/"){step();step();closed=true;break;}step();}
   if(!closed)return `unterminated-comment at ${startLine}:${startCol}`;
   continue;
  }
  if(ch==="\""||ch==="'"){
   const startLine=line,startCol=col;
   step();
   let closed=false;
   while(i<n&&text[i]!=="\n"){
    if(text[i]==="\\"){step();if(i<n)step();continue;}
    if(text[i]===ch){step();closed=true;break;}
    step();
   }
   if(!closed)return `unterminated-string at ${startLine}:${startCol}`;
   mark("a","");continue;
  }
  if(ch==="`"){const startLine=line,startCol=col;step();const error=template(startLine,startCol);if(error!==null)return error;mark("a","");continue;}
  if(ch==="("||ch==="["||ch==="{"){stack.push({c:ch,line,col,tl:0,tc:0});step();mark(ch,"");continue;}
  if(ch===")"||ch==="]"||ch==="}"){
   const top=stack.pop();
   if(top===undefined)return `unexpected-delimiter ${ch} at ${line}:${col}`;
   if(top.c==="T"){
    if(ch!=="}")return `mismatched-delimiter ${ch} at ${line}:${col}`;
    step();
    const error=template(top.tl,top.tc);
    if(error!==null)return error;
    mark("a","");continue;
   }
   if(CLOSER_V1[top.c]!==ch)return `mismatched-delimiter ${ch} at ${line}:${col}`;
   step();mark(ch,"");continue;
  }
  if(ch==="/"){
   const regex=prev===""||REGEX_AFTER_CHAR_V1.includes(prev)||(prev==="!"&&!(prev2!==""&&"a)]".includes(prev2)))||(prev==="a"&&REGEX_AFTER_WORD_V1.has(word));
   if(regex){
    const saved={i,line,col};
    step();
    let inClass=false,closed=false;
    while(i<n&&text[i]!=="\n"){
     const c=text[i]!;
     if(c==="\\"){step();if(i<n&&text[i]!=="\n")step();continue;}
     if(c==="[")inClass=true;
     else if(c==="]")inClass=false;
     else if(c==="/"&&!inClass){step();closed=true;break;}
     step();
    }
    if(closed){mark("a","");continue;}
    i=saved.i;line=saved.line;col=saved.col;
   }
   step();mark("/","");continue;
  }
  if(wordStart(code)||(code>=48&&code<=57)){
   const from=i;
   while(i<n&&wordChar(text.charCodeAt(i))){step();}
   mark("a",text.slice(from,i));continue;
  }
  if(ch===" "||ch==="\t"||ch==="\n"||ch==="\r"){step();continue;}
  mark(ch,"");step();
 }
 const top=stack.pop();
 if(top===undefined)return null;
 return top.c==="T"?`unterminated-string at ${top.tl}:${top.tc}`:`unclosed-delimiter ${top.c} at ${top.line}:${top.col}`;
}

/** 🔎️ Scans Rust for unterminated strings (plain and raw), nested block comments that never end, and unbalanced brackets; character literals and lifetimes are told apart by the quote that closes them. */
function scanRustV1(text:string):string|null{
 const n=text.length,stack:Frame[]=[];
 let i=0,line=1,col=1;
 const step=():void=>{const code=text.charCodeAt(i);if(code===10){line++;col=1;i++;return;}if(code>=0xD800&&code<=0xDBFF&&i+1<n)i+=2;else i++;col++;};
 while(i<n){
  const ch=text[i]!,code=text.charCodeAt(i);
  if(ch==="/"&&text[i+1]==="/"){while(i<n&&text[i]!=="\n")step();continue;}
  if(ch==="/"&&text[i+1]==="*"){
   const startLine=line,startCol=col;
   let depth=0;
   while(i<n){
    if(text[i]==="/"&&text[i+1]==="*"){depth++;step();step();continue;}
    if(text[i]==="*"&&text[i+1]==="/"){depth--;step();step();if(depth===0)break;continue;}
    step();
   }
   if(depth!==0)return `unterminated-comment at ${startLine}:${startCol}`;
   continue;
  }
  if(ch==="\""){
   const startLine=line,startCol=col;
   step();
   let closed=false;
   while(i<n){
    if(text[i]==="\\"){step();if(i<n)step();continue;}
    if(text[i]==="\""){step();closed=true;break;}
    step();
   }
   if(!closed)return `unterminated-string at ${startLine}:${startCol}`;
   continue;
  }
  if(ch==="'"){
   if(text[i+1]==="\\"){
    step();step();if(i<n)step();
    let guard=0;
    while(i<n&&text[i]!=="'"&&text[i]!=="\n"&&guard++<12)step();
    if(text[i]==="'")step();
    continue;
   }
   if(i+2<n&&text[i+2]==="'"&&text[i+1]!=="\n"){step();step();step();continue;}
   step();continue;
  }
  if(ch==="("||ch==="["||ch==="{"){stack.push({c:ch,line,col,tl:0,tc:0});step();continue;}
  if(ch===")"||ch==="]"||ch==="}"){
   const top=stack.pop();
   if(top===undefined)return `unexpected-delimiter ${ch} at ${line}:${col}`;
   if(CLOSER_V1[top.c]!==ch)return `mismatched-delimiter ${ch} at ${line}:${col}`;
   step();continue;
  }
  if(wordStart(code)){
   const from=i,startLine=line,startCol=col;
   while(i<n&&wordChar(text.charCodeAt(i)))step();
   const run=text.slice(from,i);
   if(run==="r"||run==="br"||run==="cr"){
    let at=i,hashes=0;
    while(text[at]==="#"){hashes++;at++;}
    if(text[at]==="\""){
     while(i<at+1)step();
     const close="\""+"#".repeat(hashes);
     let closed=false;
     while(i<n){if(text.startsWith(close,i)){for(let k=0;k<close.length;k++)step();closed=true;break;}step();}
     if(!closed)return `unterminated-string at ${startLine}:${startCol}`;
    }
   }
   continue;
  }
  step();
 }
 const top=stack.pop();
 return top===undefined?null:`unclosed-delimiter ${top.c} at ${top.line}:${top.col}`;
}

const transpilers=new Map<string,{scan:(code:string)=>unknown}>();
const LOADERS_V1:Readonly<Record<string,string>>={".ts":"ts",".mts":"ts",".cts":"ts",".tsx":"tsx",".js":"js",".mjs":"js",".cjs":"js",".jsx":"jsx"};

/** 🩻️ The syntax error of a file, or null when it parses: the structural scan of its family (the same in Rust), then for scripts the Bun transpiler as a second opinion (`invalid-syntax`, TypeScript daemon only); JSON is parsed strictly (`invalid-json`). Other files are never judged, and neither is a file of NUL bytes only (torn storage after a power loss, restored from the store by the apply path, never an edit in progress). */
export function syntaxErrorV1(path:string,text:string,policy:ModuleHoldPolicyV1=MODULE_HOLD_POLICY_V1):string|null{
 const family=syntaxFamilyV1(path,policy);
 if(family===undefined||text.length>0&&!/[^\0]/.test(text))return null;
 if(family==="json"){try{JSON.parse(text);return null;}catch{return "invalid-json";}}
 if(family==="rust")return scanRustV1(text);
 const scanned=scanScriptV1(text);
 if(scanned!==null)return scanned;
 const bun=(globalThis as {Bun?:{Transpiler:new(options:{loader:string})=>{scan:(code:string)=>unknown}}}).Bun;
 const loader=LOADERS_V1[path.slice(path.lastIndexOf("."))];
 if(bun===undefined||loader===undefined)return null;
 let transpiler=transpilers.get(loader);
 if(transpiler===undefined){transpiler=new bun.Transpiler({loader});transpilers.set(loader,transpiler);}
 try{transpiler.scan(text);return null;}catch{return "invalid-syntax";}
}

type HeldV1=Readonly<{sinceMs:number}>;
type ForcedV1=Readonly<{sinceMs:number;reason:ModuleReasonV1;detail:string|null;importer:string|null}>;

/** 🛑️ The hold of the half-finished modules of one replica: the index, the modules that wait and the findings of the modules published inconsistent after the bound. */
export class ModuleHoldV1{
 readonly index=new ModuleIndexV1();
 private readonly held=new Map<string,HeldV1>();
 private readonly forced=new Map<string,ForcedV1>();
 private readonly broken=new Set<string>();
 readonly policy:ModuleHoldPolicyV1;
 constructor(policy:ModuleHoldPolicyV1=MODULE_HOLD_POLICY_V1){this.policy=policy;}

 /** 🚦️ Decides what happens with a changed module now: it passes when consistent (and its content becomes the published baseline), waits while it is not, and is forced through when the wait reached the bound. */
 decide(path:string,facts:ModuleFactsV1,exists:(path:string)=>boolean,now:number):ModuleDecisionV1{
  this.index.observe(path,facts);
  return this.settle(path,this.index.judge(path,facts,exists),now,()=>{this.broken.delete(path);this.index.commit(path,facts);});
 }

 /** 🗑️ Decides what happens with the delete of a module now: it passes when no live module imports it any more (the index forgets it), waits while one does, and is forced through at the bound. */
 decideDelete(path:string,exists:(path:string)=>boolean,now:number):ModuleDecisionV1{
  const importer=this.index.liveImporter(path,exists);
  return this.settle(path,importer===null?{reason:"consistent",detail:null,importer:null}:{reason:"deleted-module",detail:null,importer},now,()=>this.index.forget(path));
 }

 /** 🩻️ Decides what happens with a file whose syntax was checked: it passes when it parses (and its earlier syntax hold ends), waits while it does not, and is forced through at the bound. A file that was already published unparsable (a deliberately broken fixture) is not held again. */
 decideSyntax(path:string,error:string|null,now:number):ModuleDecisionV1{
  if(error===null)return this.settle(path,{reason:"consistent",detail:null,importer:null},now,()=>{this.broken.delete(path);});
  if(this.broken.has(path))return this.settle(path,{reason:"consistent",detail:null,importer:null},now,()=>{});
  return this.settle(path,{reason:"syntax-error",detail:error,importer:null},now,()=>{this.broken.add(path);});
 }

 private settle(path:string,verdict:Readonly<{reason:ModuleReasonV1;detail:string|null;importer:string|null}>,now:number,commit:()=>void):ModuleDecisionV1{
  const was=this.held.get(path);
  if(verdict.reason==="consistent"){
   this.held.delete(path);this.forced.delete(path);commit();
   return {action:"pass",...verdict,released:was!==undefined};
  }
  const since=was?.sinceMs??now;
  if(now-since>=this.policy.holdMilliseconds){
   this.held.delete(path);this.forced.set(path,{sinceMs:since,...verdict});commit();
   return {action:"force",...verdict,released:false};
  }
  this.held.set(path,{sinceMs:since});
  return {action:"hold",...verdict,released:false};
 }

 /** 🩺️ The bilingual findings of the modules published inconsistent, newest bound first; a finding ends when the module is consistent again or after the policy age. */
 findings(origin:string,now:number):readonly ModuleFindingV1[]{
  for(const [path,row] of this.forced)if(now-row.sinceMs>=this.policy.findingMilliseconds+this.policy.holdMilliseconds)this.forced.delete(path);
  return [...this.forced.entries()].sort((left,right)=>left[1].sinceMs-right[1].sinceMs||(left[0]<right[0]?-1:1)).slice(0,this.policy.findingLimit).map(([path,row])=>{
   const variables={path,detail:row.detail??"",importer:row.importer??"",seconds:Math.round(this.policy.holdMilliseconds/1000)},key=`finding.module-inconsistent.${row.reason}`;
   return {version:1,kind:"module-inconsistent",origin,reason:row.reason,count:1,sinceMs:row.sinceMs,sample:(row.importer===null?[path]:[path,row.importer]).map(text=>clippedTextV1(text,FINDING_TEXT_MAXIMUM)),en:moduleHoldTextV1("en",key,variables),de:moduleHoldTextV1("de",key,variables)};
  });
 }

 /** 📊️ How many modules wait. */
 get waiting():number{return this.held.size;}
}

/** 💬️ Renders one message of the catalogue in one language; no language is assumed. */
export function moduleHoldTextV1(language:"en"|"de",key:string,variables:Readonly<Record<string,string|number>>):string{
 return renderBoundedMessageV1((texts.messages as Readonly<Record<string,Readonly<Record<"en"|"de",string>>>>),key,language,variables,FINDING_TEXT_MAXIMUM);
}
