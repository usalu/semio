import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";

const runtimeVersion=(name:"unicode"|"icu"):string=>{const version=process.versions[name];if(version===undefined)throw Error(`the runtime reports no ${name} version`);return version;};
const points=(text:string):number[]=>Array.from(text,char=>char.codePointAt(0) as number);
const assigned=(point:number):boolean=>!(point>=0xd800&&point<=0xdfff)&&!(point>=0xac00&&point<=0xd7a3);
const text=(...parts:number[]):string=>String.fromCodePoint(...parts);

type Table=Readonly<{unicode:string;icu:string;decompose:readonly (readonly [number,readonly number[]])[];order:readonly (readonly [number,number])[];compose:readonly (readonly [number,number,number])[]}>;

/** 🧮️ Computes the normalization tables from the canonical mappings of the runtime's ICU: the full canonical decomposition of every code point that has one, the canonical combining order of the non-starters (as ranks: equal rank is equal class, only the order is observable) and every primary composition pair (first, second, composite). Hangul syllables stay algorithmic in the clients. */
export function computeNormalizeTableV1():Table{
 const decompose:(readonly [number,readonly number[]])[]=[],compose:(readonly [number,number,number])[]=[],marks:number[]=[];
 for(let point=0;point<=0x10ffff;point++){
  if(!assigned(point))continue;
  const own=text(point),full=own.normalize("NFD");
  if(full!==own){
   decompose.push([point,points(full)]);
   if(own.normalize("NFC")===own){
    const parts=points(full),head=text(...parts.slice(0,-1)).normalize("NFC");
    if(Array.from(head).length!==1)throw Error(`composition head of ${point.toString(16)} is not one code point`);
    compose.push([head.codePointAt(0) as number,parts.at(-1) as number,point]);
   }
   continue;
  }
  const raised=Array.from(`á${own}`.normalize("NFD")),lowered=Array.from(`a${own}̣`.normalize("NFD"));
  if(point===0x301||point===0x323||raised[1]===own||lowered[1]==="̣")marks.push(point);
 }
 const before=(first:number,second:number):boolean=>Array.from(`a${text(first,second)}`.normalize("NFD"))[1]===text(second);
 const ranked=marks.sort((left,right)=>left===right?0:before(left,right)?1:before(right,left)?-1:0);
 const order:(readonly [number,number])[]=[];
 let rank=0;
 ranked.forEach((point,index)=>{
  const previous=ranked[index-1] as number;
  if(index>0&&before(previous,point))throw Error("combining order is not monotone");
  if(index>0&&before(point,previous))rank++;
  order.push([point,rank]);
 });
 return {unicode:runtimeVersion("unicode"),icu:runtimeVersion("icu"),decompose,order,compose};
}

/** 📝️ Renders the table as the checked-in JSON text: the header, then eight entries per line of each part. */
export function renderNormalizeTableV1(table:Table):string{
 const rows=(entries:readonly unknown[]):string=>{
  const lines:string[]=[];
  for(let index=0;index<entries.length;index+=8)lines.push(`  ${entries.slice(index,index+8).map(entry=>JSON.stringify(entry)).join(",")}`);
  return lines.join(",\n");
 };
 return `{\n "version": 1,\n "unicode": "${table.unicode}",\n "icu": "${table.icu}",\n "decompose": [\n${rows(table.decompose)}\n ],\n "order": [\n${rows(table.order)}\n ],\n "compose": [\n${rows(table.compose)}\n ]\n}\n`;
}

const escape=(value:string):string=>JSON.stringify(value).replace(/[^ -~]/gu,char=>{const code=char.codePointAt(0) as number;return code>0xffff?`\\u${(0xd800+((code-0x10000)>>10)).toString(16)}\\u${(0xdc00+((code-0x10000)&0x3ff)).toString(16)}`:`\\u${code.toString(16).padStart(4,"0")}`;});

/** 🧫️ Language-agnostic vectors: every decomposable code point, its decomposition and a deterministic mixture of letters and marks with the NFC of the runtime. */
export function renderNormalizeVectorsV1(table:Table):string{
 const cases:string[]=[],add=(value:string):void=>{cases.push(`  [${escape(value)},${escape(value.normalize("NFC"))}]`);};
 for(const [point,parts] of table.decompose){add(text(point));add(text(...parts));add(`a${text(point)}́`);}
 const alphabet=[...table.order.map(entry=>entry[0]),...table.compose.map(entry=>entry[0]),...table.compose.map(entry=>entry[1]),0x61,0x41,0x2126,0x212b,0x1100,0x1161,0x11a8,0xac00,0xac01,0xd7a3,0x1e9b,0x344,0x958,0x1d15e];
 let seed=0x2545f491;
 const next=(limit:number):number=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed%limit;};
 for(let round=0;round<1200;round++)add(text(...Array.from({length:1+next(6)},()=>alphabet[next(alphabet.length)] as number)));
 return `{\n "version": 1,\n "unicode": "${table.unicode}",\n "cases": [\n${cases.join(",\n")}\n ]\n}\n`;
}

if(import.meta.main){
 const table=computeNormalizeTableV1(),file=join(import.meta.dirname,"🔣️.json"),vectors=join(import.meta.dirname,"..","🧪️tests","🧫️fixtures","normalize.json"),body=renderNormalizeTableV1(table),cases=renderNormalizeVectorsV1(table);
 if(process.argv.includes("--check")){
  if(readFileSync(file,"utf8")!==body||readFileSync(vectors,"utf8")!==cases){console.error("normalization tables differ from this runtime's ICU: run the script without --check");process.exit(1);}
  console.log("normalization tables equal this runtime's ICU");
 }else{writeFileSync(file,body);writeFileSync(vectors,cases);console.log(`wrote ${file} and ${vectors}`);}
}
