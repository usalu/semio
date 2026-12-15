/** 🏷️ Contract: the apply takes working-tree manifests and source first, then other working-tree paths, then `.git` refs, then the bulk objects, newest first inside a class, so a backlog of any size never delays a source file (the norm catalogue-model crate stayed unapplied behind 975 000 entries on 2026-12-11).
 * @see ../⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json */
import {expect,test} from "bun:test";
import vectors from "../⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json" with {type:"json"};
import {applyClassV1,applyOrderV1,createdBeforeEditsV1} from "../🟦️.ts";

test("every vector gets its class",()=>{for(const {path,class:expected} of vectors.cases)expect(applyClassV1(path)).toBe((expected) as never);});

test("a source file that arrived last is applied before 100 000 older objects and other files, newest first",()=>{
 const names:string[]=[],ms:number[]=[];
 for(let index=0;index<100_000;index++){names.push(`.git/objects/${(index%256).toString(16).padStart(2,"0")}/${index}`);ms.push(1000+index);}
 for(let index=0;index<50_000;index++){names.push(`docs/file-${index}.md`);ms.push(500+index);}
 names.push("a/old/Cargo.toml","a/new/🦀️.rs","a/newest/Cargo.toml");ms.push(10,20,30);
 const ids=Int32Array.from(names.map((_,index)=>index)),taken=applyOrderV1(ids,id=>names[id]!,ms,ms.map(()=>0),4000);
 expect([...taken.slice(0,3)].map(id=>names[id])).toEqual(["a/newest/Cargo.toml","a/new/🦀️.rs","a/old/Cargo.toml"]);
 expect(names[taken[3]!]).toBe("docs/file-49999.md");
 expect(taken.length).toBe(4000);
 expect(taken.every(id=>!names[id]!.startsWith(".git/"))).toBe(true);
 const rest=applyOrderV1(Int32Array.from([0,1,names.length-1]),id=>names[id]!,ms,ms.map(()=>0),10);
 expect(names[rest[0]!]).toBe("a/newest/Cargo.toml");
});

test("every order vector is applied class by class, newest first inside each class",()=>{
 for(const order of vectors.orders){
  const names=order.entries.map(entry=>entry.path),ms=order.entries.map(entry=>entry.ms),counter=order.entries.map(entry=>(entry as {counter?:number}).counter??0);
  const taken=applyOrderV1(Int32Array.from(names.keys()),id=>names[id]!,ms,counter,names.length);
  expect([...taken].map(id=>names[id])).toEqual(order.expected);
 }
});

test("every wave vector lands the never-applied paths before the edits of known paths",()=>{
 for(const wave of vectors.waves){
  const ids=wave.ids.map((_,index)=>index),known=wave.known as Record<string,string>,split=createdBeforeEditsV1(ids,id=>{const operation=known[wave.ids[id]!];return operation===undefined?undefined:{operation};});
  expect(split.fresh.map(id=>wave.ids[id])).toEqual(wave.fresh);
  expect(split.edits.map(id=>wave.ids[id])).toEqual(wave.edits);
 }
});
