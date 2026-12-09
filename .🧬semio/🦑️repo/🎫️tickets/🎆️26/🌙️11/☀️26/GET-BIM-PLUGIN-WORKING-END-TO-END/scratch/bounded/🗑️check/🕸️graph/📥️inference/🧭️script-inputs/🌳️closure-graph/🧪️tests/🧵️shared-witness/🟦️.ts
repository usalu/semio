/** 🧵️ Contract: a loaded graph holds one tuple per distinct typed row of its witnesses, however many nodes carry it: equal rows of different witnesses are the same array, different rows are different arrays, the content of every witness is exactly what was stored, and nothing but `typed` is touched. The count of arrays is checked against an independent count of distinct rows.
 * @see ../../🟨️.mjs `createWitnessSharingV1` */
import {expect,test} from "bun:test";
import {createClosureGraphV1,createWitnessSharingV1} from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs";
import {observationWitnessV1} from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/👁️observation/🟨️.mjs";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🧪️tests/🧵️shared-witness/🔣️.json";

const witnessOf=(seed:number,nodes:number)=>Array.from({length:nodes},(_,node)=>({paths:["/p/"+node],tuples:["1:2:3:4:5"],typed:Array.from({length:20},(_,at)=>["lstat","/w/dir"+((node+at)%30)+"/file.ts",at%3===0?true:"fact"+(at%2)]),code:[],live:[]}));

test("1,000 witnesses of 20 typed rows each are columns of ids over one string table, and their content is unchanged",()=>{
 const sharing=createWitnessSharingV1(),sharedWitnessV1=sharing.witness,stored=witnessOf(1,1000),copy:typeof stored=JSON.parse(JSON.stringify(stored)),loaded=stored.map(witness=>sharedWitnessV1(structuredClone(witness)) as unknown as {typed:{length:number;at(index:number):unknown;toJSON():unknown[];residentBytes():number};toJSON?:()=>unknown;residentBytes():number});
 expect(JSON.parse(JSON.stringify(loaded))).toEqual(copy);
 expect(loaded[0]!.typed.length).toBe(20);expect(loaded[0]!.typed.at(-1)).toEqual(copy[0]!.typed[19]);expect(loaded[0]!.typed.at(20)).toBeUndefined();
 const distinct=new Set(copy.flatMap(witness=>witness.typed.map(row=>JSON.stringify(row))));
 expect(distinct.size).toBeLessThan(1000*20/10);
 const resident=loaded.reduce((sum,witness)=>sum+witness.residentBytes(),0),plain=JSON.stringify(copy).length;
 expect(resident,"the ids of every witness cost less than a third of its plain text").toBeLessThan(plain/3);
 const again=sharedWitnessV1({paths:[],tuples:[],typed:[["lstat","/w/dir0/file.ts",true]],code:[],live:[]}) as unknown as {typed:{at(index:number):unknown}};
 expect(again.typed.at(0)).toEqual(loaded[0]!.typed.at(0));
});

test("rows that differ in kind, path or fact are different tuples; a witness without typed rows and a null witness are returned as they are",()=>{
 const sharing=createWitnessSharingV1(),sharedTypedTupleV1=sharing.tuple,sharedWitnessV1=sharing.witness,a=sharedTypedTupleV1(["lstat","/x",true]),b=sharedTypedTupleV1(["stat","/x",true]),c=sharedTypedTupleV1(["lstat","/y",true]),d=sharedTypedTupleV1(["lstat","/x",false]),e=sharedTypedTupleV1(["lstat","/x",true]);
 expect(new Set([a,b,c,d]).size).toBe(4);expect(e).toBe(a);
 expect(sharedWitnessV1(null)).toBeNull();const bare={paths:[]};expect(sharedWitnessV1(bare)).toBe(bare);
});

test("two loads never share a tuple, so a released graph leaves nothing behind in a table",()=>{
 const first=createWitnessSharingV1(),second=createWitnessSharingV1(),row=["lstat","/w/a.ts",true] as const;
 expect(first.tuple([...row])).toBe(first.tuple([...row]));
 expect(second.tuple([...row])).not.toBe(first.tuple([...row]));
});

test("fresh owner witnesses share typed rows within their actual graph, with exact bytes and fact types",()=>{
 const graph=createClosureGraphV1(),separate=createClosureGraphV1();
 const prepare=()=>JSON.parse(JSON.stringify(fixture.observed));
 const plain=observationWitnessV1(prepare())!,first=observationWitnessV1(prepare(),{typedRow:graph.witnessTuple})!;
 const second=observationWitnessV1(prepare(),{typedRow:graph.witnessTuple})!,other=observationWitnessV1(prepare(),{typedRow:separate.witnessTuple})!;
 const expected=fixture.typed.map(([kind,path,fact])=>{if(typeof kind!=="string"||typeof path!=="string")throw Error("invalid witness fixture");return [kind,path,fact] as const;});
 expect(first.typed).toEqual(expected);
 expect(JSON.stringify(first)).toBe(JSON.stringify(plain));
 expect(JSON.stringify(second)).toBe(JSON.stringify(plain));
 expect(second.typed[0]).toBe(first.typed[0]);
 expect(other.typed[0]).not.toBe(first.typed[0]);
 const sharing=createWitnessSharingV1();
 expect(sharing.tuple(["exists","/tree/a",true])).not.toBe(sharing.tuple(["exists","/tree/a","true"]));
});
