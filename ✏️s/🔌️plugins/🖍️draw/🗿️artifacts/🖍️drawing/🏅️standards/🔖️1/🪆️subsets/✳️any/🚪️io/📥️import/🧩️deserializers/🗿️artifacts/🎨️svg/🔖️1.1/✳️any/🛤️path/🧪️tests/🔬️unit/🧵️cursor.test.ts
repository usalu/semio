import {expect,test} from "bun:test";
import {DOMParser} from "@xmldom/xmldom";
import {SVGLoader} from "three/addons/loaders/SVGLoader.js";
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};
import long from "../🧫️fixtures/🧵️cursor.json" with {type:"json"};
import {EditableSvgPathCursor} from "../../🧵️cursor.ts";
import {parseEditableSvgPath} from "../../🟦️.ts";

const drain=(cursor:EditableSvgPathCursor,budget:number)=>{let turns=1;while(!cursor.advance(budget))turns++;return{turns,...cursor.finish()};};
const withDom=(run:()=>void)=>{const previous=Reflect.get(globalThis,"DOMParser");Reflect.set(globalThis,"DOMParser",DOMParser);try{run();}finally{if(previous===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",previous);}};
const oracle=(source:string)=>new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${source}"/></svg>`).paths[0]!;

test("the path cursor yields exact neutral paths at every budget and cancels without output",()=>withDom(()=>{
 for(const row of fixture){
  for(const budget of [1,2,100]){const read=drain(new EditableSvgPathCursor(row.source),budget);if(row.after===null)expect(read.error,row.name).toBeDefined();else{expect(read.error,row.name).toBeUndefined();expect(read.segments,row.name).toEqual(row.after);}}
  if(row.after&&row.after.length>1){const cursor=new EditableSvgPathCursor(row.source);expect(cursor.advance(1)).toBe(false);expect(()=>cursor.finish()).toThrow();cursor.cancel();expect(()=>cursor.advance(1)).toThrow();expect(()=>cursor.finish()).toThrow();}
  if(row.source&&row.after)expect(oracle(row.source)).toBeDefined();
 }
}));

test("a long relative run is read a bounded number of commands at a time",()=>withDom(()=>{
 const source=`M${long.initial.join(" ")}`+` l${long.relative.join(" ")}`.repeat(long.repetitions)+` L${long.absolute.join(" ")}`;
 const {turns,segments}=drain(new EditableSvgPathCursor(source),7);expect(turns).toBe(Math.ceil((long.repetitions+3)/7));expect(segments.length).toBe(long.repetitions+2);
 for(let n=1;n<=long.repetitions;n++)expect(segments[n]).toEqual({kind:"line",to:[long.initial[0]!+n*long.relative[0]!,long.initial[1]!+n*long.relative[1]!]});
 expect(segments.at(-1)).toEqual({kind:"line",to:long.end});
 expect(oracle(source).subPaths[0]!.getPoints().at(-1)!.toArray()).toEqual(long.end);
}));

test("compact numbers and arc flags read the same at every budget, and malformed data names its offset",()=>withDom(()=>{
 for(const source of long.valid){const expected=parseEditableSvgPath(source);for(const budget of [1,3,11])expect(drain(new EditableSvgPathCursor(source),budget).segments,source).toEqual(expected);oracle(source).subPaths[0]!.getPoints().at(-1)!.toArray().forEach((value,axis)=>expect(value,source).toBeCloseTo((expected.at(-1) as {to:number[]}).to[axis]!,6));}
 for(const row of long.invalid){const read=drain(new EditableSvgPathCursor(row.source),1);expect(read.error?.message,row.source).toContain(row.error);expect(read.segments.length).toBe(1);}
}));
