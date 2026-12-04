import {createHash} from "node:crypto";
import {lexRustV1,maskRustSourceV1} from "../../../⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts";

/** 🧩️ One item of a Rust source: its name, kind, whether a dependant can name it, the digest of its normalised text (bodies of unobservable functions removed), the names of its members (fields, variants, trait members) and every identifier its text mentions. */
export type RustItemV1=Readonly<{name:string;kind:string;exposed:boolean;digest:string;members:readonly string[];mentions:readonly string[]}>;
/** 📑️ The items of one source file, the first path segment of every `pub use ...::*`, and whether the file could not be read (then nothing is known about it). */
export type RustSurfaceV1=Readonly<{items:readonly RustItemV1[];globs:readonly string[];unreadable:boolean}>;

const KEYWORDS=new Set(["fn","struct","enum","union","trait","type","const","static","mod","use"]),MODIFIERS=new Set(["unsafe","async","const","extern","default","safe","auto"]),SKIPPED=new Set(["pub","fn","mut","impl","for","where","dyn","unsafe","crate","self","super","as","in","ref","Self"]);
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const word=/[A-Za-z_\u0080-￿][A-Za-z0-9_\u0080-￿]*/gu;
type Token=NonNullable<ReturnType<typeof lexRustV1>>[number];
const NONE:RustSurfaceV1=Object.freeze({items:[],globs:[],unreadable:true});

/** 🔭️ Reads the items of a Rust source: every item of a keyword kind (public or not, so a private type that a public one holds is seen; a private `use` is not an item, no dependant can see it), `impl` block (its header names are its names), `macro_rules!` and member, as the tokens of its text joined with one space, so comments, spacing and every function body (observable or not) is left out of a digest, so a body edit, a comment or spacing never changes it; attributes and visibility are part of it. An item is exposed when it is `pub` (not `pub(crate)` and the like), an `impl` or a macro. Names made by item-position macros are not seen. */
export function rustSurfaceV1(text:string):RustSurfaceV1{
 const masked=maskRustSourceV1(text),tokens=lexRustV1(masked.void?text:masked.masked);
 if(tokens===undefined)return NONE;
 const partner=new Int32Array(tokens.length).fill(-1),stack:number[]=[],open:Record<string,string>={"(":")","[":"]","{":"}"};
 for(let at=0;at<tokens.length;at++){
  const t=tokens[at]!;
  if(t.kind!=="p")continue;
  if(open[t.text]!==undefined)stack.push(at);
  else if(t.text===")"||t.text==="]"||t.text==="}"){const from=stack.pop();if(from===undefined||open[tokens[from]!.text]!==t.text)return NONE;partner[from]=at;partner[at]=from;}
 }
 if(stack.length)return NONE;
 const is=(at:number,value:string):boolean=>at>=0&&at<tokens.length&&tokens[at]!.kind==="p"&&tokens[at]!.text===value,id=(at:number):string|undefined=>at>=0&&at<tokens.length&&tokens[at]!.kind==="id"?tokens[at]!.text:undefined;
 const boundary=(at:number):boolean=>at<0||is(at,"}")||is(at,";")||is(at,"{")||is(at,"]");
 const end=(from:number):number=>{
  for(let at=from;at<tokens.length;at++){
   if(is(at,"(")||is(at,"[")){at=partner[at]!;continue;}
   if(is(at,"{"))return partner[at]!;
   if(is(at,";"))return at;
  }
  return tokens.length-1;
 };
 const items:RustItemV1[]=[],globs:string[]=[];
 const signature=(from:number,to:number):readonly Token[]=>{
  while(is(from-1,"]")&&is(partner[from-1]!-1,"#"))from=partner[from-1]!-1;
  const kept:Token[]=[];
  for(let at=from;at<=to;at++){
   kept.push(tokens[at]!);
   if(id(at)!=="fn"||id(at+1)===undefined)continue;
   let stop=at+2;
   while(stop<=to&&!is(stop,"{")&&!is(stop,";"))stop=is(stop,"(")||is(stop,"[")?partner[stop]!+1:stop+1;
   if(stop>to)continue;
   for(let k=at+1;k<=stop;k++)kept.push(tokens[k]!);
   if(is(stop,"{")){kept.push(tokens[partner[stop]!]!);at=partner[stop]!;}else at=stop;
  }
  return kept;
 };
 const push=(kind:string,exposed:boolean,names:readonly string[],from:number,to:number,members:readonly string[]=[]):void=>{
  const slice=signature(from,to),digest=sha(slice.map(t=>t.text).join(" ")),mentions=[...new Set(slice.filter(t=>t.kind==="id").map(t=>t.text))];
  for(const name of new Set(names))items.push({name,kind,exposed,digest,members,mentions});
 };
 const members=(kind:string,from:number,to:number):readonly string[]=>{
  let body=from;
  while(body<=to&&!is(body,"{"))body=is(body,"(")||is(body,"[")?partner[body]!+1:body+1;
  if(body>to)return [];
  const names:string[]=[];
  for(let at=body+1;at<partner[body]!;at++){
   if(is(at,"(")||is(at,"[")||is(at,"{")){at=partner[at]!;continue;}
   const name=id(at);
   if(name===undefined||SKIPPED.has(name))continue;
   if(kind==="struct"||kind==="union"){if(is(at+1,":"))names.push(name);}
   else if(kind==="enum"){if(is(at-1,"{")||is(at-1,",")||is(at-1,"]"))names.push(name);}
   else if(kind==="trait"){const before=id(at-1);if(before==="fn"||before==="type"||before==="const")names.push(name);}
  }
  return names;
 };
 for(let at=0;at<tokens.length;at++){
  const head=id(at);
  if(head===undefined)continue;
  if(head==="macro_rules"&&is(at+1,"!")&&id(at+2)!==undefined){push("macro",true,[id(at+2)!],at,is(at+3,"{")?partner[at+3]!:end(at+3));continue;}
  if(head==="impl"&&(boundary(at-1)||id(at-1)==="unsafe"||id(at-1)==="default")){
   let stop=at+1;
   while(stop<tokens.length&&!is(stop,"{")&&!is(stop,";"))stop=is(stop,"(")||is(stop,"[")?partner[stop]!+1:stop+1;
   push("impl",true,tokens.slice(at+1,stop).filter(t=>t.kind==="id"&&!SKIPPED.has(t.text)).map(t=>t.text),at,is(stop,"{")?partner[stop]!:stop);
   continue;
  }
  if(!KEYWORDS.has(head))continue;
  if(head==="const"&&["fn","unsafe","async","extern"].includes(id(at+1)??""))continue;
  let back=at-1;
  while(back>=0&&((id(back)!==undefined&&MODIFIERS.has(id(back)!))||(tokens[back]!.kind==="str"&&id(back-1)==="extern")))back--;
  let exposed=false;
  if(id(back)==="pub"){exposed=true;back--;}
  else if(is(back,")")&&id(partner[back]!-1)==="pub")back=partner[back]!-2;
  if(!boundary(back))continue;
  const last=end(at);
  if(head==="use"){
   const names:string[]=[],first=id(at+1);
   for(let k=at+1;k<=last;k++){const name=id(k);if(name!==undefined&&!SKIPPED.has(name))names.push(name);if(exposed&&is(k,"*")&&is(k-1,":")&&first!==undefined&&!SKIPPED.has(first))globs.push(first);}
   if(exposed)push("use",true,names,back+1,last);
   continue;
  }
  const name=id(id(at+1)==="mut"?at+2:at+1);
  if(name===undefined)continue;
  push(head,exposed,[name],back+1,last,members(head,at,last));
 }
 return {items,globs:[...new Set(globs)].sort(),unreadable:false};
}

const named=(items:readonly RustItemV1[]):Map<string,Set<string>>=>{
 const map=new Map<string,Set<string>>();
 for(const item of items)for(const name of [item.name,...item.members]){const set=map.get(name)??new Set<string>();set.add(item.digest);map.set(name,set);}
 return map;
};

/** ⚖️ The names whose declarations differ between two item lists: added, removed or with another digest (a member name changes with its parent). Sorted. */
export function rustChangedNamesV1(before:readonly RustItemV1[],after:readonly RustItemV1[]):readonly string[]{
 const one=named(before),two=named(after),changed:string[]=[];
 for(const name of new Set([...one.keys(),...two.keys()])){
  const a=one.get(name),b=two.get(name);
  if(a===undefined||b===undefined||a.size!==b.size||[...a].some(digest=>!b.has(digest)))changed.push(name);
 }
 return Object.freeze(changed.sort());
}

/** 🌊️ Adds to a set of changed names every item of the same crate (public or not) whose text mentions one of them, over and over until nothing is added: a dependant that never names a changed type still sees it through the items that hold or return it. */
export function rustTaintedNamesV1(seed:Iterable<string>,items:readonly RustItemV1[]):ReadonlySet<string>{
 const names=new Set(seed);
 for(let grew=true;grew;){
  grew=false;
  for(const item of items){
   if(!item.mentions.some(mention=>mention!==item.name&&names.has(mention)))continue;
   for(const name of [item.name,...item.members])if(!names.has(name)){names.add(name);grew=true;}
  }
 }
 return names;
}

/** 🚪️ The names a dependant can write: those of the exposed items (and their members) among a set of names. Sorted. */
export function rustExposedNamesV1(names:ReadonlySet<string>,items:readonly RustItemV1[]):readonly string[]{
 const exposed=new Set<string>();
 for(const item of items)if(item.exposed)for(const name of [item.name,...item.members])if(names.has(name))exposed.add(name);
 return Object.freeze([...exposed].sort());
}

/** 🔎️ The identifiers a text mentions out of a set of names (comments and strings count, so the answer can only be too large). */
export function rustMentionsV1(text:string,names:ReadonlySet<string>):ReadonlySet<string>{
 const found=new Set<string>();
 for(const match of text.matchAll(word))if(names.has(match[0]))found.add(match[0]);
 return found;
}
