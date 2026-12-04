import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {openProvenanceV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

/** 🪦️ Contract: the provenance holds a row only for an entry the store still holds. A removal forgets the row in memory and by a forget line of the journal, a reopen replays the lines to the same rows as an independent Python replay, and `retain` drops the rows of entries removed while no server watched. */
const here=fileURLToPath(new URL(".",import.meta.url)),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const directory=()=>{const path=mkdtempSync(join(tmpdir(),"prov-forget-"));scratch.push(path);mkdirSync(join(path,"fleet"),{recursive:true});return path;};
type Row=Readonly<{n:string;k:string;y:string;o?:string}>;
const sorted=(rows:readonly Row[])=>[...rows].sort((a,b)=>`${a.n}\u0000${a.k}\u0000${a.y}`<`${b.n}\u0000${b.k}\u0000${b.y}`?-1:1);

test("a reopened provenance holds exactly the rows the journal leaves, as the independent Python replay does on every fixture case",async()=>{
 for(const row of fixture.cases){
  const root=directory();writeFileSync(join(root,"fleet","provenance.jsonl"),row.journal.map(line=>JSON.stringify(line)).join("\n")+"\n");
  const provenance=await openProvenanceV1(root),names=new Set(row.journal.map(line=>JSON.stringify([line.n,line.k,line.y])));
  const live:Row[]=[];for(const name of names){const [n,k,y]=JSON.parse(name) as [string,string,string],held=provenance.of(n,k,y);if(held!==undefined)live.push({n,k,y,o:held.origin});}
  expect(sorted(live),row.name).toEqual(row.live);
  expect(provenance.entries(),row.name).toBe(row.live.length);
  await provenance.flush();
 }
 const python=spawnSync("python3",["-I",resolve(here,"🐍️.py"),resolve(here,"🧫️fixtures/🔣️.json")],{encoding:"utf8"});
 if(python.error===undefined)expect(python.stdout.trim(),python.stderr).toBe(`ok ${fixture.cases.length}`);
});

test("after many record and forget cycles the rows equal the live entries, in memory and after a reopen, and the journal compacts",async()=>{
 const root=directory(),first=await openProvenanceV1(root),live=new Set<string>();
 for(let round=0;round<20;round++){
  for(let at=0;at<500;at++){const key=`r${round}-${at}`;first.record("main","ac",key,"g1-m01");live.add(key);}
  for(const key of [...live].slice(0,450)){first.forget("main","ac",key);live.delete(key);}
  expect(first.entries(),`round ${round}`).toBe(live.size);
 }
 await first.flush();
 const second=await openProvenanceV1(root);
 expect(second.entries(),"the reopened rows are the live entries").toBe(live.size);
 for(const key of live)expect(second.of("main","ac",key)?.origin).toBe("g1-m01");
 const lines=readFileSync(join(root,"fleet","provenance.jsonl"),"utf8").split("\n").filter(Boolean).length;
 expect(lines,"the journal stays within twice the rows (or the floor of 1000) plus one batch").toBeLessThanOrEqual(2*Math.max(live.size,1000)+1000);
 await second.flush();
});

test("retain drops the rows of entries the store no longer holds and keeps the rest, also across a reopen",async()=>{
 const root=directory(),first=await openProvenanceV1(root);
 for(let at=0;at<100;at++)first.record("main",at%2===0?"ac":"cas",`k${at}`,"g1-m01");
 first.retain((namespace,kind,key)=>namespace==="main"&&kind==="ac"&&Number(key.slice(1))<50);
 expect(first.entries()).toBe(25);
 await first.flush();
 const second=await openProvenanceV1(root);
 expect(second.entries()).toBe(25);
 expect(second.of("main","cas","k1")).toBeUndefined();
 expect(second.of("main","ac","k48")?.origin).toBe("g1-m01");
 await second.flush();
});
