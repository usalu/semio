/** 🧵️ Contract: a loaded graph holds one tuple per distinct typed row of its witnesses, however many nodes carry it: equal rows of different witnesses are the same array, different rows are different arrays, the content of every witness is exactly what was stored, and nothing but `typed` is touched. The count of arrays is checked against an independent count of distinct rows.
 * @see ../../🟨️.mjs `createWitnessSharingV1` */
import {expect,test} from "bun:test";
import {createWitnessSharingV1} from "../../🟨️.mjs";

const witnessOf=(seed:number,nodes:number)=>Array.from({length:nodes},(_,node)=>({paths:["/p/"+node],tuples:["1:2:3:4:5"],typed:Array.from({length:20},(_,at)=>["lstat","/w/dir"+((node+at)%30)+"/file.ts",at%3===0?true:"fact"+(at%2)]),code:[],live:[]}));

test("1,000 witnesses of 20 typed rows each share one tuple per distinct row, and their content is unchanged",()=>{
 const sharing=createWitnessSharingV1(),sharedWitnessV1=sharing.witness,stored=witnessOf(1,1000),copy:typeof stored=JSON.parse(JSON.stringify(stored)),loaded=stored.map(witness=>sharedWitnessV1(structuredClone(witness)) as typeof witness);
 expect(loaded.map(witness=>({...witness,typed:witness.typed.map(row=>[...row])}))).toEqual(copy);
 const distinct=new Set(copy.flatMap(witness=>witness.typed.map(row=>JSON.stringify(row)))),arrays=new Set<unknown>(loaded.flatMap(witness=>witness.typed));
 expect(arrays.size).toBe(distinct.size);expect(distinct.size).toBeLessThan(1000*20/10);
 const first=loaded[0]!.typed[0],again=sharedWitnessV1({paths:[],tuples:[],typed:[["lstat","/w/dir0/file.ts",true]],code:[],live:[]}) as {typed:unknown[]};
 expect(again.typed[0]).toBe(first);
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
