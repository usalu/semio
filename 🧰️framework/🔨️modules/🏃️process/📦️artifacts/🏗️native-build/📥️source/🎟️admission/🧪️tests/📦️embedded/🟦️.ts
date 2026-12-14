import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{basename}from"node:path";
import{admitCargoSourceBoundariesV1}from"../../🟦️.ts";
import{readCargoCompilationGraphV1}from"../../../../🕸️units/🟦️.ts";
import{refuseProcessV1}from"../../../../../../📖️texts/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../🔒️leases/🟦️.ts";
import graphCorpus from"../../../../🕸️units/🧪️tests/🧫️fixtures/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};

const control:ResourceLeaseControl={signal:new AbortController().signal,remainingMilliseconds:()=>60000,async publish(){},async yieldContinuation(){}};
function graphOf(){const raw=graphCorpus.cases[graphCorpus.identicalUnits.case]!.units[graphCorpus.identicalUnits.unit]!;return readCargoCompilationGraphV1({version:1,units:[{...structuredClone(raw),dependencies:[]}],roots:[0]},graphCorpus.metadata,"/repo");}

for(const row of corpus.cases)test("source admission: "+row.id,async()=>{
 const db=new Database(":memory:");try{const graph=graphOf(),unit=graph.units[0]!,entry=row.id==="authored-exceeds-source-budget"?row.source+row.other.repeat(row.repeat):row.source,other=row.other.repeat(row.repeat),physical=new Map([[unit.entry,entry]]);if(row.id!=="authored-exceeds-source-budget")physical.set(unit.entry.replace(/[^/]+$/u,row.id.startsWith("embedded-then-authored")?"both.rs":"data.txt"),other);
 db.exec("drop table if exists inputs;create table inputs(path text,kind text,bytes integer)");db.query("insert into inputs values(?,?,?)").run(unit.entry,"source",Buffer.byteLength(entry));if(row.id!=="authored-exceeds-source-budget")db.query("insert into inputs values(?,?,?)").run([...physical.keys()][1],row.id.startsWith("embedded-then-authored")?"source":"embedded",Buffer.byteLength(other));const oracle=db.query<{accepted:number;files:number},[number]>("select coalesce(sum(case when kind='source' then bytes else 0 end),0)<=? accepted,count(*) files from inputs").get(row.limit)!;expect(Boolean(oracle.accepted),row.id).toBe(row.accepted);
 const run=admitCargoSourceBoundariesV1(graph,"/repo",{version:1,maxSourceBytes:row.limit,maxSourceFiles:8,maxActiveLines:100},control,{async recheck(){},async cfg(){return[];},async read(path,_control,request){const value=physical.get(path);if(value===undefined)return null;const bytes=new TextEncoder().encode(value);if(!request.remainingFiles)throw refuseProcessV1("refused","source.read-files-exhausted",{file:path,remainingFiles:request.remainingFiles});if(bytes.length>request.maximumBytes)throw refuseProcessV1("refused","source.read-bytes-exceeded",{file:path,observedBytes:bytes.length,maximumBytes:request.maximumBytes});return bytes;}});
 if(!row.accepted){await expect(run,row.id).rejects.toMatchObject({key:"process.source.boundary-exceeded"});return;}await run;expect(unit.sourceInputs.length,row.id).toBe(oracle.files);expect(unit.sourceInputs.length,row.id).toBe(row.files);expect(new Set(unit.sourceInputs.map(input=>input.path)).size,row.id).toBe(oracle.files);if(row.id==="embedded-then-authored-one-identity")expect(unit.sourceInputs.filter(input=>basename(input.path)==="both.rs")).toHaveLength(1);
 }finally{db.close();}
});
