import {existsSync,lstatSync,realpathSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {landScanV1,type TokenV1} from "../🔭️scan/🟦️.ts";

/** 🧾️ One read of a JSON import that the JSON file cannot answer: the script, the import specifier, the dotted `path` that stops at a missing key (`(unparsable)` when the file is no JSON). */
export type LandJsonReachRowV1=Readonly<{file:string;specifier:string;path:string}>;

const physicalJsonV1=(base:string,target:string):boolean=>{const info=lstatSync(target);return info.isFile()&&!info.isSymbolicLink()&&realpathSync(target)===resolve(realpathSync(base),relative(base,target));};

/** 🧾️ Reports missing exact literal JSON targets in the reached overlay scripts. */
export function landMissingJsonFilesV1(root:string,files:readonly string[]):readonly LandJsonReachRowV1[]{
 const base=resolve(root),rows=new Map<string,LandJsonReachRowV1>();
 for(const file of [...new Set(files)].sort()){
  let source:string;try{source=landLiveTextV1(resolve(base,file));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"||(error as NodeJS.ErrnoException).code==="ENOTDIR")continue;throw error;}
  const tokens=landScanV1(source),specifiers:string[]=[];
  for(let i=0;i<tokens.length;i++){
   const token=tokens[i];if(token?.[0]!=="str")continue;
   const before=tokens.slice(Math.max(0,i-3),i).map(row=>row[1]),after=tokens.slice(i+1,i+8).map(row=>row[1]);
   const relative=token[1].startsWith("./")||token[1].startsWith("../"),call=(before.at(-1)==="("&&["import","require"].includes(before.at(-2)??"")&&before.at(-3)!=="."&&(after[0]===")"||after[0]===","));
   if(relative&&(before.at(-1)==="from"||before.at(-1)==="import"||call))specifiers.push(token[1]);
   if(before.join(" ")==="new URL ("&&after.slice(0,7).join(" ")===", import . meta . url )"&&!/^(?:[a-z][a-z0-9+.-]*:|[\\/])/iu.test(token[1])&&!token[1].includes("\\"))specifiers.push(token[1]);
   if(before.at(-1)===","&&tokens.slice(Math.max(0,i-8),i).map(row=>row[1]).join(" ")==="join ( import . meta . dir ,"&&after[0]===")")specifiers.push(token[1]);
  }
  for(const specifier of specifiers){
   const literal=specifier.split(/[?#]/u,1)[0]!;if(!literal.endsWith(".json")||isAbsolute(literal))continue;
   const target=resolve(base,dirname(file),literal),path=relative(base,target).split(sep).join("/");
   let present=false;
   if(path!==".."&&!path.startsWith("../")&&!isAbsolute(path))try{present=physicalJsonV1(base,target);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT"&&(error as NodeJS.ErrnoException).code!=="ENOTDIR")throw error;}
   if(!present){const row={file,specifier,path};rows.set(JSON.stringify(row),row);}
  }
 }
 return Object.freeze([...rows.values()]);
}

const MEMBERS=new Set(Object.getOwnPropertyNames(Array.prototype).concat(Object.getOwnPropertyNames(Map.prototype),Object.getOwnPropertyNames(Object.prototype)));
const isPlain=(value:unknown):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&!Array.isArray(value);

const NON_ENDERS=new Set(["new","await","typeof","void","delete","yield","async","function","class","extends","as","in","of","instanceof","satisfies","keyof","readonly","is","infer","unique","abstract","static","public","private","protected","declare","enum","interface","type","import","export","default","else","return","throw","case","do","if","for","while"]);
const CLOSE:Readonly<Record<string,string>>={"(":")","[":"]","{":"}"};

/** 🏷️ Reads one binding target at `at` (a name, or an object or array pattern with renames, defaults and rests) and adds the names it declares; answers the index after the target. */
function pattern(tokens:readonly TokenV1[],at:number,names:Set<string>):number{
 const [kind,value]=tokens[at]??["punct",""];
 if(kind==="word"){names.add(value);return at+1;}
 if(value!=="{"&&value!=="[")return at+1;
 const close=CLOSE[value]!;let index=at+1;
 while(index<tokens.length&&tokens[index]![1]!==close){
  if(tokens[index]![1]===","){index++;continue;}
  if(tokens[index]![1]==="..."||tokens[index]![1]==="."){while(tokens[index]?.[1]===".")index++;}
  const named=value==="{"&&tokens[index]![0]==="word"&&tokens[index+1]?.[1]===":";
  if(named)index+=2;
  else if(value==="{"&&tokens[index]![0]==="word"&&tokens[index+1]?.[1]!=="="&&tokens[index+1]?.[1]!==","&&tokens[index+1]?.[1]!==close){index++;continue;}
  index=pattern(tokens,index,names);
  let depth=0;
  while(index<tokens.length&&(depth>0||tokens[index]![1]!==","&&tokens[index]![1]!==close)){
   const text=tokens[index]![1];
   if(CLOSE[text]!==undefined)depth++;else if(text===")"||text==="]"||text==="}")depth--;
   index++;
  }
 }
 return index+1;
}

/** 🏷️ The names declared by the declarator list that follows `const`, `let` or `var` (token index `start` is the first token after the keyword): every name of every comma-separated declarator, destructuring patterns included; the list ends at `;`, at a closing bracket of the enclosing scope, or where a new statement starts after a finished initializer. A pure function.
 * @see ../🧪️tests/🧾️json-reach/🟦️.ts */
export function landDeclaredNamesV1(tokens:readonly TokenV1[],start:number):ReadonlySet<string>{
 const names=new Set<string>();let index=start,depth=0,expectName=true;
 while(index<tokens.length){
  const [kind,value]=tokens[index]!;
  if(expectName){index=pattern(tokens,index,names);expectName=false;continue;}
  if(depth===0){
   if(value===";")break;
   if(value===","){expectName=true;index++;continue;}
  }
  if(CLOSE[value]!==undefined)depth++;
  else if(value===")"||value==="]"||value==="}"){if(depth===0)break;depth--;}
  else if(depth===0&&kind==="word"&&!NON_ENDERS.has(value)){
   const before=tokens[index-1]!;
   if(index>start&&(before[0]==="word"&&!NON_ENDERS.has(before[1])||before[0]==="str"||before[0]==="num"||before[1]===")"||before[1]==="]"||before[1]==="}"))break;
  }
  index++;
 }
 return names;
}

/** 🔎️ Lists the reads `binding.a.b.c` of the default imports of `.json` files (`import binding from "./x.json" with {type:"json"}`) in the given scripts (checkout-relative, under `root`) whose chain leaves the JSON document: a key that is absent from a plain object, or a document that does not parse. A chain ends silently at an array, a primitive or a computed access; a binding that the script declares again (`const`, `let`, `var` at any place of a comma-chained list or a destructuring pattern, `function`, `class`, an arrow parameter) is no read of the document, and a first key that is a member of arrays, maps or objects (`map`, `length`, `get`) is a call on a shadowing value, not a key. This is the fault of a schema edit that drops a definition its readers still dereference at import time (`TypeError: undefined is not an object`): the import of the readiness role breaks on every host the replica reaches.
 * @see ../🔬️gates/🟦️.ts `landDanglingImportsV1` @see ../🧪️tests/🧾️json-reach/🟦️.ts */
export function landJsonReachV1(root:string,files:readonly string[],read:(path:string)=>string=landLiveTextV1):readonly LandJsonReachRowV1[]{
 const rows=new Map<string,LandJsonReachRowV1>(),documents=new Map<string,unknown>();
 for(const file of files){
  const path=resolve(root,file);
  if(!existsSync(path)||!/\.(?:ts|tsx|mts|cts|mjs|cjs|js|jsx)$/u.test(file)||file.endsWith(".d.ts"))continue;
  const tokens=landScanV1(read(path)),bound=new Map<string,string>();
  for(let index=0;index+3<tokens.length;index++){
   const [first,name,from,specifier]=[tokens[index]!,tokens[index+1]!,tokens[index+2]!,tokens[index+3]!];
   if(first[1]==="import"&&name[0]==="word"&&from[1]==="from"&&specifier[0]==="str"&&specifier[1].startsWith(".")&&specifier[1].endsWith(".json"))bound.set(name[1],specifier[1]);
  }
  for(let index=0;index<tokens.length;index++){
   const [kind,value]=tokens[index]!;
   if(kind==="word"&&bound.has(value)&&(["function","class"].includes(tokens[index-1]?.[1]??"")||tokens[index+1]?.[1]==="=>"))bound.delete(value);
   if(kind==="word"&&["const","let","var"].includes(value))for(const name of landDeclaredNamesV1(tokens,index+1))bound.delete(name);
  }
  if(bound.size===0)continue;
  const note=(specifier:string,at:string)=>rows.set(file+"\0"+specifier+"\0"+at,{file,specifier,path:at});
  for(let index=0;index<tokens.length;index++){
   const [kind,value]=tokens[index]!,specifier=kind==="word"?bound.get(value):undefined;
   if(specifier===undefined||tokens[index-1]?.[1]==="."||tokens[index-1]?.[1]==="import")continue;
   const target=resolve(dirname(path),specifier);
   if(!existsSync(target))continue;
   if(!documents.has(target))try{documents.set(target,JSON.parse(read(target)));}catch{documents.set(target,undefined);note(specifier,"(unparsable)");}
   let node=documents.get(target);
   if(node===undefined)continue;
   const walked:string[]=[];
   for(let at=index+1;tokens[at]?.[1]==="."&&tokens[at+1]?.[0]==="word"&&isPlain(node);at+=2){
    const key=tokens[at+1]![1];
    if(walked.length===0&&MEMBERS.has(key)&&!Object.hasOwn(node,key))break;
    walked.push(key);
    if(!Object.hasOwn(node,key)){note(specifier,walked.join("."));break;}
    node=node[key];
   }
  }
 }
 return Object.freeze([...rows.values()]);
}
