import {expect,test} from "vitest";
import equal from "fast-deep-equal";
import fixture from "./finding-coverage.json";
import {createFindingCoverageV1} from "./finding-coverage.ts";

test("finding coverage matches independent map and set accounting",()=>{
 for(const row of fixture.cases){
  const flat=row.windows.flat(), ids=flat.map(item=>item.text.match(/r-\d{6}/g)??[]), mapping=new Map<string,string>(), reverse=new Map<string,string>();let valid=true;
  flat.forEach((item,index)=>{const found=ids[index]!;if(found.length!==1||!item.text.includes("requirement.orphan")||!fixture.expected.includes(found[0]!))valid=false;const id=found[0]!;if(mapping.has(id)&&mapping.get(id)!==item.key||reverse.has(item.key)&&reverse.get(item.key)!==id)valid=false;mapping.set(id,item.key);reverse.set(item.key,id)});
  const oracle=valid&&equal([...mapping.keys()].sort(),[...fixture.expected].sort());expect(oracle,row.name).toBe(row.accepted);
  const coverage=createFindingCoverageV1(fixture.expected,fixture.prefix);
  const run=()=>{for(const window of row.windows)coverage.observe(window);coverage.finish()};
  if(row.accepted)expect(run,row.name).not.toThrow();else expect(run,row.name).toThrow();
 }
});

test("two thousand overlapping windows expose a missing middle finding",()=>{
 const ids=Array.from({length:2000},(_,i)=>"r-"+String(i+1).padStart(6,"0"));
 const windows=Array.from({length:100},(_,i)=>ids.slice(i*20,Math.min(ids.length,i*20+24)).map((id,j)=>({key:"d"+(i*20+j+1),text:"requirement.orphan "+id})));
 const oracle=[...new Set(windows.flat().map(row=>row.text.split(" ")[1]!))].sort();expect(equal(oracle,[...ids].sort())).toBe(true);
 const complete=createFindingCoverageV1(ids,"r-");for(const window of windows)complete.observe(window);expect(()=>complete.finish()).not.toThrow();
 const missing=createFindingCoverageV1(ids,"r-");for(const window of windows)missing.observe(window.filter(row=>!row.text.endsWith("r-001001")));expect(()=>missing.finish()).toThrow("Incomplete finding identity coverage");
});

test("ordered localized diagnostics reject changed order, ordinal and message",()=>{
 const ids=["r-000001","r-000002","r-000003"], message=(id:string)=>"requirement "+id+" is not linked";
 const rows=ids.map((id,i)=>({key:"architect-checks.diagnostic."+(i+1),text:"Warning · requirement.orphan "+message(id)}));
 const run=(windows:typeof rows[])=>{const c=createFindingCoverageV1(ids,"r-",{message,firstOrdinal:1});for(const w of windows)c.observe(w);c.finish()};
 const cases=[{windows:[rows.slice(0,2),rows.slice(1)],valid:true},{windows:[[rows[1]!,rows[0]!],rows.slice(2)],valid:false},{windows:[[{...rows[0]!,key:"architect-checks.diagnostic.9"}],rows.slice(1)],valid:false},{windows:[[{...rows[0]!,text:rows[0]!.text.replace("not linked","linked")}],rows.slice(1)],valid:false}];
 for(const c of cases){
  const ordered=c.windows.every(window=>{const ranks=window.map(row=>ids.findIndex(id=>row.text.includes(message(id))));return equal(ranks,[...ranks].sort((a,b)=>a-b));});
  const keyed=c.windows.flat().every(row=>{const index=ids.findIndex(id=>row.text.includes(message(id)));return index>=0&&row.key===`architect-checks.diagnostic.${index+1}`;});
  expect(ordered&&keyed).toBe(c.valid);
  if(c.valid)expect(()=>run(c.windows)).not.toThrow();else expect(()=>run(c.windows)).toThrow();
 }
});

test("ordered coverage rejects a corrupted middle among two thousand findings",()=>{
 const ids=Array.from({length:2000},(_,i)=>"r-"+String(i+1).padStart(6,"0"));
 const message=(id:string)=>"requirement "+id+" is not linked";
 const rows=ids.map((id,i)=>({key:"architect-checks.diagnostic."+(i+1),text:"requirement.orphan "+message(id)}));
 const windows=Array.from({length:100},(_,i)=>rows.slice(i*20,i*20+24));
 const oracle=windows.flat().map(row=>row.text.slice(row.text.indexOf("r-"),row.text.indexOf("r-")+8));
 expect(equal([...new Set(oracle)],ids)).toBe(true);
 const run=(input:typeof windows)=>{const c=createFindingCoverageV1(ids,"r-",{message,firstOrdinal:1});for(const w of input)c.observe(w);c.finish()};
 expect(()=>run(windows)).not.toThrow();
 const corrupted=windows.map(w=>w.map(row=>row.key==="architect-checks.diagnostic.1001"?{...row,text:row.text.replace("not linked","linked")}:row));
 expect(()=>run(corrupted)).toThrow("Finding message changed");
});
