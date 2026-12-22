/** 🧫️ Fixture update mode: a normal test run never writes a tracked fixture; it compares and fails with a diff. Only the one switch (`SEMIO_FIXTURES_UPDATE=1`) rewrites fixtures, and a guard scans the test sources so no test writes into its own source location outside this helper.
 * @see ./🔣️.json
 * @see ./README.md
 */
import {createHash} from "node:crypto";
import {existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import {bindCatalogV1,textV1,type TextValuesV1} from "../../🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};

/** 🔀️ The one switch: its environment variable, the value that enables the update mode and the excerpt bound of a diff. */
export const FIXTURE_UPDATE_SWITCH_V1=Object.freeze(schema.definitions.Switch.const);
/** 🛡️ The scan policy of the guard. */
export const FIXTURE_GUARD_POLICY_V1=Object.freeze(schema.definitions.Guard.const);
const CATALOG=bindCatalogV1("fixture-update",texts);

/** 🚦️ How a run treats fixtures. */
export type FixtureModeV1="normal"|"update";
/** 🏁️ What the update mode did with one fixture. */
export type FixtureOutcomeV1="same"|"written";
/** 🔺️ Why a normal run refused a fixture.
 * @see ./🔣️.json `definitions.Mismatch` */
export type FixtureMismatchV1=Readonly<{path:string;kind:"missing"|"changed";expectedBytes:number|null;actualBytes:number;expectedLines:number|null;actualLines:number;expectedSha256:string|null;actualSha256:string;line:number|null;expectedLine:string|null;actualLine:string|null}>;
/** 🚨️ One guard finding.
 * @see ./🔣️.json `definitions.Finding` */
export type FixtureFindingV1=Readonly<{path:string;line:number;kind:"write"|"switch";detail:string}>;
type LanguageV1="en"|"de";

/** 🚦️ The mode of this run: `update` only when the one switch holds exactly its enabled value. */
export const fixtureModeV1=(environment:NodeJS.ProcessEnv=process.env):FixtureModeV1=>environment[FIXTURE_UPDATE_SWITCH_V1.environment]===FIXTURE_UPDATE_SWITCH_V1.enabled?"update":"normal";

/** 🌍️ The languages of a message: the chosen one, else both (no default language). */
export const fixtureLanguagesV1=(environment:NodeJS.ProcessEnv=process.env):readonly LanguageV1[]=>environment.SEMIO_LANGUAGE==="de"?["de"]:environment.SEMIO_LANGUAGE==="en"?["en"]:["en","de"];

const linesOf=(text:string):number=>text===""?0:text.split("\n").length-(text.endsWith("\n")?1:0);
const shortSha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex").slice(0,12);
const decode=(bytes:Uint8Array):string=>new TextDecoder("utf-8",{fatal:false}).decode(bytes);
const bytesOf=(value:string|Uint8Array):Uint8Array=>typeof value==="string"?new TextEncoder().encode(value):value;
const cut=(text:string):string=>{const points=Array.from(text);return points.length<=FIXTURE_UPDATE_SWITCH_V1.excerptCharacters?text:points.slice(0,FIXTURE_UPDATE_SWITCH_V1.excerptCharacters).join("")+"…";};
const equalBytes=(left:Uint8Array,right:Uint8Array):boolean=>left.length===right.length&&Buffer.compare(left,right)===0;

/** 🔺️ The summary of a fixture a normal run refuses: sizes, line counts, short hashes and the first differing line (`expected` null: the fixture is missing). */
export function fixtureMismatchV1(path:string,expected:string|Uint8Array|null,actual:string|Uint8Array):FixtureMismatchV1{
 const after=bytesOf(actual),afterText=decode(after);
 if(expected===null)return {path,kind:"missing",expectedBytes:null,actualBytes:after.length,expectedLines:null,actualLines:linesOf(afterText),expectedSha256:null,actualSha256:shortSha(after),line:null,expectedLine:null,actualLine:null};
 const before=bytesOf(expected),beforeText=decode(before),left=beforeText.split("\n"),right=afterText.split("\n");
 let line:number|null=null,expectedLine:string|null=null,actualLine:string|null=null;
 for(let index=0;index<Math.max(left.length,right.length);index++){
  const a=left[index],b=right[index];
  if(a!==b){line=index+1;expectedLine=a===undefined?null:cut(a);actualLine=b===undefined?null:cut(b);break;}
 }
 return {path,kind:"changed",expectedBytes:before.length,actualBytes:after.length,expectedLines:linesOf(beforeText),actualLines:linesOf(afterText),expectedSha256:shortSha(before),actualSha256:shortSha(after),line,expectedLine,actualLine};
}

/** 🗣️ The mismatch as a sentence in each requested language. */
export function fixtureMismatchTextV1(mismatch:FixtureMismatchV1,languages:readonly LanguageV1[]):string{
 return languages.map(language=>{
  const none=textV1(CATALOG.catalog,"absent",language),shown=(value:string|number|null):string|number=>value===null?none:typeof value==="string"?JSON.stringify(value):value;
  const base:TextValuesV1={path:mismatch.path,actualBytes:mismatch.actualBytes,actualLines:mismatch.actualLines,actualSha256:mismatch.actualSha256,switch:FIXTURE_UPDATE_SWITCH_V1.environment,enabled:FIXTURE_UPDATE_SWITCH_V1.enabled};
  return mismatch.kind==="missing"?textV1(CATALOG.catalog,"mismatch.missing",language,base):textV1(CATALOG.catalog,"mismatch.changed",language,{...base,expectedBytes:shown(mismatch.expectedBytes),expectedLines:shown(mismatch.expectedLines),expectedSha256:shown(mismatch.expectedSha256),line:shown(mismatch.line),expectedLine:shown(mismatch.expectedLine),actualLine:shown(mismatch.actualLine)});
 }).join(" / ");
}

/** 🚫️ A normal run met a fixture that would change; `mismatch` carries the diff. */
export class FixtureMismatchErrorV1 extends Error{
 readonly mismatch:FixtureMismatchV1;
 constructor(mismatch:FixtureMismatchV1,languages:readonly LanguageV1[]){super(fixtureMismatchTextV1(mismatch,languages));this.name="FixtureMismatchError";this.mismatch=mismatch;}
}

/** 🧫️ Holds a test output against its committed fixture. Normal run: equal bytes pass, anything else throws {@link FixtureMismatchErrorV1} and writes nothing. Update mode: a differing or missing fixture is written atomically (a hidden file beside it, then a rename). */
export function expectFixtureV1(path:string,actual:string|Uint8Array,environment:NodeJS.ProcessEnv=process.env):FixtureOutcomeV1{
 const after=bytesOf(actual),before=existsSync(path)?new Uint8Array(readFileSync(path)):null;
 if(before!==null&&equalBytes(before,after))return "same";
 if(fixtureModeV1(environment)==="normal")throw new FixtureMismatchErrorV1(fixtureMismatchV1(path,before,after),fixtureLanguagesV1(environment));
 mkdirSync(dirname(path),{recursive:true});
 const temporary=join(dirname(path),`.${process.pid}.fixture-update`);
 try{writeFileSync(temporary,after);renameSync(temporary,path);}finally{rmSync(temporary,{force:true});}
 return "written";
}

const OPEN="([{",CLOSE=")]}";
const word=(c:string|undefined):boolean=>c!==undefined&&/[A-Za-z0-9_$]/u.test(c);
const blankRange=(chars:string[],text:string,start:number,end:number):void=>{for(let index=start;index<end;index++)if(text[index]!=="\n")chars[index]=" ";};
const REGEX_KEYWORDS=new Set(["return","typeof","case","in","of","new","delete","void","throw","yield","await","instanceof","else","do"]);

function lexScript(text:string):string{
 const out=[...text.split("")],n=text.length;
 const wordBefore=(index:number):string=>{let start=index;while(start>=0&&word(text[start]))start--;return text.slice(start+1,index+1);};
 const regexStart=(index:number,last:string):boolean=>{
  if(text.startsWith("//",index)||text.startsWith("/*",index))return false;
  if(last==="")return true;
  if(last.length===1&&!word(last))return "(,=:[!&|?{};+-*%<>~^".includes(last);
  return REGEX_KEYWORDS.has(last);
 };
 const template=(start:number):number=>{
  let index=start;
  while(index<n){
   if(text[index]==="\\"){index+=2;continue;}
   if(text[index]==="`")return index+1;
   if(text.startsWith("${",index)){index=code(index+2,true);continue;}
   index++;
  }
  return n;
 };
 const code=(start:number,until:boolean):number=>{
  let index=start,depth=0,last="";
  while(index<n){
   const c=text[index]!;
   if(text.startsWith("//",index)){const end=text.indexOf("\n",index);const stop=end<0?n:end;blankRange(out,text,index,stop);index=stop;continue;}
   if(text.startsWith("/*",index)){const end=text.indexOf("*/",index+2);const stop=end<0?n:end+2;blankRange(out,text,index,stop);index=stop;continue;}
   if(c==="'"||c==="\""){let end=index+1;while(end<n&&text[end]!==c&&text[end]!=="\n")end+=text[end]==="\\"?2:1;end=Math.min(end+1,n);blankRange(out,text,index,end);index=end;last="a";continue;}
   if(c==="`"){const end=template(index+1);blankRange(out,text,index,end);index=end;last="a";continue;}
   if(c==="/"&&regexStart(index,last)){
    let end=index+1,klass=false;
    while(end<n&&text[end]!=="\n"){
     if(text[end]==="\\"){end+=2;continue;}
     if(text[end]==="[")klass=true;else if(text[end]==="]")klass=false;else if(text[end]==="/"&&!klass)break;
     end++;
    }
    end=Math.min(end+1,n);
    while(end<n&&/[A-Za-z0-9_]/u.test(text[end]!))end++;
    blankRange(out,text,index,end);index=end;last="a";continue;
   }
   if(c==="{")depth++;
   else if(c==="}"){if(depth===0&&until)return index+1;depth--;}
   if(!/\s/u.test(c))last=word(c)?wordBefore(index):c;
   index++;
  }
  return n;
 };
 code(0,false);
 return out.join("");
}

const RUST_RAW=/b?r(#*)"/y,RUST_CHAR=/'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'/y;
function lexRust(text:string):string{
 const out=[...text.split("")],n=text.length;
 let index=0;
 while(index<n){
  const c=text[index]!;
  if(text.startsWith("//",index)){const end=text.indexOf("\n",index);const stop=end<0?n:end;blankRange(out,text,index,stop);index=stop;continue;}
  if(text.startsWith("/*",index)){let depth=1,end=index+2;while(end<n&&depth){if(text.startsWith("/*",end)){depth++;end+=2;}else if(text.startsWith("*/",end)){depth--;end+=2;}else end++;}blankRange(out,text,index,end);index=end;continue;}
  if(c==="b"||c==="r"){
   RUST_RAW.lastIndex=index;const raw=RUST_RAW.exec(text);
   if(raw!==null&&(index===0||!/[A-Za-z0-9_]/u.test(text[index-1]!))){const close="\""+raw[1];const found=text.indexOf(close,RUST_RAW.lastIndex);const end=found<0?n:found+close.length;blankRange(out,text,index,end);index=end;continue;}
  }
  if(c==="\""||(c==="b"&&text.startsWith("b\"",index)&&(index===0||!/[A-Za-z0-9_]/u.test(text[index-1]!)))){let end=index+(c==="b"?2:1);while(end<n&&text[end]!=="\"")end+=text[end]==="\\"?2:1;end=Math.min(end+1,n);blankRange(out,text,index,end);index=end;continue;}
  if(c==="'"){RUST_CHAR.lastIndex=index;const char=RUST_CHAR.exec(text);if(char!==null){blankRange(out,text,index,RUST_CHAR.lastIndex);index=RUST_CHAR.lastIndex;continue;}}
  index++;
 }
 return out.join("");
}

const PYTHON_STRING=/(?:[rRbBuUfF]{1,2})?('''|"""|'|")/y;
function lexPython(text:string):string{
 const out=[...text.split("")],n=text.length;
 let index=0;
 while(index<n){
  const c=text[index]!;
  if(c==="#"){const end=text.indexOf("\n",index);const stop=end<0?n:end;blankRange(out,text,index,stop);index=stop;continue;}
  if(c==="'"||c==="\""||(/[rRbBuUfF]/u.test(c)&&(index===0||!/[A-Za-z0-9_]/u.test(text[index-1]!)))){
   PYTHON_STRING.lastIndex=index;const opened=PYTHON_STRING.exec(text);
   if(opened!==null){
    const quote=opened[1]!;
    let end=PYTHON_STRING.lastIndex;
    while(end<n&&!text.startsWith(quote,end)){if(quote.length===1&&text[end]==="\n")break;end+=text[end]==="\\"?2:1;}
    end=Math.min(end+(text.startsWith(quote,end)?quote.length:0),n);
    blankRange(out,text,index,end);index=end;continue;
   }
  }
  index++;
 }
 return out.join("");
}

const LEXERS:Record<string,(text:string)=>string>={script:lexScript,rust:lexRust,python:lexPython};

/** 🫥️ The text of one source with every string literal and comment blanked (newlines kept, so offsets and lines stay), as the guard reads code. */
export const fixtureGuardBlankV1=(language:"script"|"rust"|"python",text:string):string=>LEXERS[language]!(text);
const flags="gmu";

function matching(blanked:string,start:number):number{
 let depth=0;
 for(let index=start;index<blanked.length;index++){
  const c=blanked[index]!;
  if(OPEN.includes(c))depth++;
  else if(CLOSE.includes(c)){depth--;if(depth===0)return index;}
 }
 return blanked.length-1;
}

function argumentsOf(blanked:string,text:string,open:number):readonly (readonly [number,number])[]{
 const end=matching(blanked,open),parts:[number,number][]=[];
 let depth=0,start=open+1;
 for(let index=open+1;index<end;index++){
  const c=blanked[index]!;
  if(OPEN.includes(c))depth++;
  else if(CLOSE.includes(c))depth--;
  else if(c===","&&depth===0){parts.push([start,index]);start=index+1;}
 }
 parts.push([start,end]);
 return parts.filter(([a,b])=>text.slice(a,b).trim()!=="");
}

function receiverOf(blanked:string,dot:number):readonly [number,number]{
 let index=dot-1;
 while(index>=0&&(blanked[index]===" "||blanked[index]==="\t"))index--;
 const end=index+1;
 while(index>=0){
  const c=blanked[index]!;
  if(CLOSE.includes(c)){
   let depth=0;
   while(index>=0){if(CLOSE.includes(blanked[index]!))depth++;else if(OPEN.includes(blanked[index]!)){depth--;if(depth===0)break;}index--;}
   index--;continue;
  }
  if(/[A-Za-z0-9_.]/u.test(c)){index--;continue;}
  break;
 }
 return [index+1,end];
}

function statementEnd(language:string,blanked:string,start:number):number{
 let depth=0;
 for(let index=start;index<blanked.length;index++){
  const c=blanked[index]!;
  if(OPEN.includes(c))depth++;
  else if(CLOSE.includes(c)){if(depth===0)return index;depth--;}
  else if(depth===0&&(c===";"||(language!=="rust"&&c==="\n")||(language==="script"&&c===",")))return index;
 }
 return blanked.length;
}

function functionBody(language:string,blanked:string,start:number):readonly [number,number]{
 if(language==="python"){
  const lineStart=blanked.lastIndexOf("\n",start-1)+1,head=blanked.slice(lineStart,start),indent=head.length-head.trimStart().length,opened=blanked.indexOf("\n",start);
  if(opened<0)return [blanked.length,blanked.length];
  let newline=opened;
  while(newline>=0&&newline+1<blanked.length){
   const next=blanked.indexOf("\n",newline+1),line=blanked.slice(newline+1,next<0?blanked.length:next);
   if(line.trim()!==""&&line.length-line.trimStart().length<=indent)return [opened,newline];
   newline=next;
  }
  return [opened,blanked.length];
 }
 const close=matching(blanked,blanked.indexOf("(",start));
 let index=close+1;
 while(index<blanked.length&&blanked[index]!=="{"&&blanked[index]!==";")index++;
 return index>=blanked.length||blanked[index]===";"?[index,index]:[index+1,matching(blanked,index)];
}

const IDENTIFIER=/(?<![\w$.])[A-Za-z_$][\w$]*/gmu,RETURN=/(?<![\w$.])return\b/gmu,ARROW=/\s*(?:async\s+)?(?:\([^()]*\)|[A-Za-z_$][\w$]*)\s*(?::[^=;]*)?=>\s*\{/ymu;

function valuesOf(language:string,blanked:string,start:number,end:number):readonly (readonly [number,number])[]{
 const spans:[number,number][]=[];
 RETURN.lastIndex=start;
 for(let found=RETURN.exec(blanked);found!==null&&found.index<end;found=RETURN.exec(blanked)){const from=found.index+found[0].length;spans.push([from,Math.min(statementEnd(language,blanked,from),end)]);}
 if(language==="rust"){
  let depth=0,last=start-1;
  for(let index=start;index<end;index++){
   const c=blanked[index]!;
   if(OPEN.includes(c))depth++;
   else if(CLOSE.includes(c)){depth--;if(depth===0&&c==="}")last=index;}
   else if(c===";"&&depth===0)last=index;
  }
  if(blanked.slice(last+1,end).trim()!=="")spans.push([last+1,end]);
 }
 return spans;
}

function bindingValues(language:string,blanked:string,start:number,end:number):readonly (readonly [number,number])[]{
 if(language==="script"){
  ARROW.lastIndex=start;
  const arrow=ARROW.exec(blanked);
  if(arrow!==null&&ARROW.lastIndex<=end){const brace=ARROW.lastIndex-1;return valuesOf(language,blanked,brace+1,matching(blanked,brace));}
 }
 return [[start,end]];
}

const escapeRegExp=(value:string):string=>value.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");

/** 🗂️ The language of a source path under the guard policy, nothing for other files. */
export const fixtureGuardLanguageV1=(path:string):string|undefined=>Object.entries(FIXTURE_GUARD_POLICY_V1.languages).find(([,rules])=>rules.extensions.some(extension=>path.endsWith(extension)))?.[0];

/** 🔎️ The guard findings of one test source (checkout-relative `/` path and its text): writes whose target is built from the file's own source location outside the update helper, and private update switches or flags. Sorted by line, kind and detail. */
export function fixtureGuardScanV1(path:string,source:string):readonly FixtureFindingV1[]{
 const language=fixtureGuardLanguageV1(path);
 if(language===undefined)return [];
 const rules=FIXTURE_GUARD_POLICY_V1.languages[language as keyof typeof FIXTURE_GUARD_POLICY_V1.languages] as (typeof FIXTURE_GUARD_POLICY_V1.languages)["python"];
 if(!rules.writes.some(write=>new RegExp(write.call,"mu").test(source))&&!rules.switches.some(pattern=>new RegExp(pattern,"mu").test(source))&&!FIXTURE_GUARD_POLICY_V1.flags.some(flag=>source.includes(flag)))return [];
 let text=source;
 for(const rewrite of rules.rewrites as readonly {pattern:string;token:string}[])text=text.replace(new RegExp(rewrite.pattern,flags),()=>rewrite.token);
 const blanked=LEXERS[language]!(text);
 const anchors=rules.anchors.map(pattern=>new RegExp(pattern,"mu")),temporary=rules.temporary.map(pattern=>new RegExp(pattern,"mu")),contents=rules.contents.map(pattern=>new RegExp(pattern,"mu"));
 type BindingV1=Readonly<{at:number;values:readonly (readonly [number,number])[];end:number}>;
 const bindings=new Map<string,BindingV1[]>();
 const bind=(name:string,binding:BindingV1):void=>{const rows=bindings.get(name)??[];rows.push(binding);bindings.set(name,rows);};
 const depths=new Int32Array(blanked.length);
 for(let index=0,depth=0;index<blanked.length;index++){depths[index]=depth;const c=blanked[index]!;depth+=OPEN.includes(c)?1:CLOSE.includes(c)?-1:0;}
 const local=(at:number,values:readonly (readonly [number,number])[])=>rules.localValues||depths[at]===0?values:[];
 const blockEnd=(at:number):number=>{for(let index=at;index<blanked.length;index++)if(depths[index]!<depths[at]!)return index;return blanked.length;};
 const following=rules.declarators===""?undefined:new RegExp(rules.declarators,"ymu");
 for(const pattern of rules.bindings)for(const match of blanked.matchAll(new RegExp(pattern,flags))){
  let name=match[1]!,at=match.index,start=match.index+match[0].length;
  for(;;){
   const end=statementEnd(language,blanked,start);
   bind(name,{at,values:local(at,bindingValues(language,blanked,start,end)),end:blockEnd(at)});
   if(following===undefined||end>=blanked.length||blanked[end]!==",")break;
   following.lastIndex=end+1;
   const chained=following.exec(blanked);
   if(chained===null)break;
   name=chained[1]!;at=chained.index;start=chained.index+chained[0].length;
  }
 }
 for(const pattern of rules.functions)for(const match of blanked.matchAll(new RegExp(pattern,flags))){const [from,to]=functionBody(language,blanked,match.index);bind(match[1]!,{at:match.index,values:local(match.index,valuesOf(language,blanked,from,to)),end:blockEnd(match.index)});}
 for(const declaration of rules.declarations as readonly {pattern:string;names:string;scope:"block"|"statement"|"body"}[]){
  const names=new RegExp(declaration.names,flags);
  for(const match of blanked.matchAll(new RegExp(declaration.pattern,flags))){
   const end=declaration.scope==="block"?blockEnd(match.index):declaration.scope==="statement"?statementEnd(language,blanked,match.index+match[0].length):functionBody(language,blanked,match.index)[1];
   for(const name of match[1]!.matchAll(names))bind(name[1]??name[0],{at:match.index,values:[],end});
  }
 }
 for(const rows of bindings.values())rows.sort((a,b)=>a.at-b.at);
 const memo=new Map<BindingV1,boolean>();
 const resolve=(name:string,at:number):BindingV1|undefined=>{const rows=bindings.get(name)!;return rows.filter(row=>row.at<at&&at<=row.end).at(-1)??rows.find(row=>row.at>=at);};
 const bound=(row:BindingV1|undefined):boolean=>{
  if(row===undefined)return false;
  const known=memo.get(row);
  if(known!==undefined)return known;
  memo.set(row,false);
  const value=row.values.length>0&&row.values.every(([a,b])=>anchored(a,b,true));
  memo.set(row,value);
  return value;
 };
 const anchored=(start:number,end:number,data:boolean):boolean=>{
  const code=blanked.slice(start,end),raw=text.slice(start,end);
  if(temporary.some(pattern=>pattern.test(raw))||(data&&contents.some(pattern=>pattern.test(raw))))return false;
  if(anchors.some(pattern=>pattern.test(code)))return true;
  for(const match of code.matchAll(IDENTIFIER))if(bindings.has(match[0])&&bound(resolve(match[0],start)))return true;
  return false;
 };
 const breaks:number[]=[];
 for(let index=text.indexOf("\n");index>=0;index=text.indexOf("\n",index+1))breaks.push(index);
 const lineOf=(offset:number):number=>{let low=0,high=breaks.length;while(low<high){const middle=(low+high)>>1;if(breaks[middle]!<offset)low=middle+1;else high=middle;}return low+1;};
 const findings:FixtureFindingV1[]=[];
 for(const write of rules.writes as readonly {call:string;target:number;mode?:number}[]){
  for(const match of blanked.matchAll(new RegExp(write.call,flags))){
   let span:readonly [number,number];
   if(write.target===-1)span=receiverOf(blanked,match.index);
   else{
    const parts=argumentsOf(blanked,text,match.index+match[0].length-1);
    if(parts.length<=write.target)continue;
    if(write.mode!==undefined){const mode=parts[write.mode];if(mode===undefined||!/[wax+]/u.test(text.slice(mode[0],mode[1]).trim().replace(/^[rbRB]+/u,"").replace(/^["']+|["']+$/gu,"")))continue;}
    span=parts[write.target]!;
   }
   if(anchored(span[0],span[1],false))findings.push({path,line:lineOf(match.index),kind:"write",detail:match[0].replace(/\s+/gu,"").replace(/\($/u,"")});
  }
 }
 const nameRule=new RegExp(FIXTURE_GUARD_POLICY_V1.switchName,"u");
 for(const pattern of rules.switches)for(const match of text.matchAll(new RegExp(pattern,flags))){
  const name=match.slice(1).find(group=>group!==undefined)!;
  if(name!==FIXTURE_UPDATE_SWITCH_V1.environment&&nameRule.test(name))findings.push({path,line:lineOf(match.index),kind:"switch",detail:name});
 }
 if(findings.some(finding=>finding.kind==="write")&&new RegExp(rules.arguments,"mu").test(blanked))for(const flag of FIXTURE_GUARD_POLICY_V1.flags)for(const match of text.matchAll(new RegExp("[\"']"+escapeRegExp(flag)+"[\"']",flags)))findings.push({path,line:lineOf(match.index),kind:"switch",detail:flag});
 return findings.sort((a,b)=>a.line-b.line||(a.kind<b.kind?-1:a.kind>b.kind?1:0)||(a.detail<b.detail?-1:a.detail>b.detail?1:0));
}

/** 🧪️ Whether a checkout-relative path is a test source: a folder named like a test collection, or a test file name. */
export const fixtureGuardTestSourceV1=(path:string):boolean=>{const parts=path.split("/");return parts.slice(0,-1).some(part=>FIXTURE_GUARD_POLICY_V1.testSegments.includes(part))||new RegExp(FIXTURE_GUARD_POLICY_V1.testNames,"u").test(parts.at(-1)!);};

const byBytes=(a:string,b:string):number=>Buffer.compare(Buffer.from(a),Buffer.from(b));

/** 🌳️ The guard findings of a checkout: every test source below the declared roots except the sanctioned helpers, sorted by path (UTF-8 bytes), line, kind and detail. Calls `progress` with each scanned folder so a long scan shows where it is; an aborted signal stops between files. */
export function fixtureGuardTreeV1(root:string,options:Readonly<{signal?:AbortSignal;progress?:(folder:string)=>void}>={}):readonly FixtureFindingV1[]{
 const policy=FIXTURE_GUARD_POLICY_V1,findings:FixtureFindingV1[]=[];
 const walk=(directory:string):void=>{
  options.progress?.(directory);
  for(const entry of readdirSync(directory,{withFileTypes:true}).sort((a,b)=>byBytes(a.name,b.name))){
   options.signal?.throwIfAborted();
   const full=join(directory,entry.name);
   if(entry.isDirectory()){if(!policy.excludedSegments.includes(entry.name))walk(full);continue;}
   if(!entry.isFile())continue;
   const path=relative(root,full).split(sep).join("/");
   if(policy.sanctioned.includes(path)||!fixtureGuardTestSourceV1(path)||fixtureGuardLanguageV1(path)===undefined)continue;
   if(lstatSync(full).size>policy.maximumBytes)continue;
   const bytes=readFileSync(full);
   let text:string;
   try{text=new TextDecoder("utf-8",{fatal:true}).decode(bytes);}catch{continue;}
   findings.push(...fixtureGuardScanV1(path,text));
  }
 };
 for(const top of policy.roots)if(existsSync(join(root,top)))walk(join(root,top));
 return findings.sort((a,b)=>byBytes(a.path,b.path)||a.line-b.line||(a.kind<b.kind?-1:a.kind>b.kind?1:0)||(a.detail<b.detail?-1:a.detail>b.detail?1:0));
}

/** 🗣️ One guard finding as a sentence in each requested language. */
export const fixtureFindingTextV1=(finding:FixtureFindingV1,languages:readonly LanguageV1[]):string=>languages.map(language=>textV1(CATALOG.catalog,finding.kind==="write"?"guard.write":"guard.switch",language,{path:finding.path,line:finding.line,detail:finding.detail,switch:FIXTURE_UPDATE_SWITCH_V1.environment,enabled:FIXTURE_UPDATE_SWITCH_V1.enabled})).join(" / ");
