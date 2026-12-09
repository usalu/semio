/** 🫳️ The holder lending rule and the tree walk it reads, on the vectors of the independent Python oracle that the Rust holder is compared with as well. */
import {expect,test} from "bun:test";
import {hostHolderLendActionV1,hostTreeWaitsV1} from "../../🎫️gate/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("The lending rule equals the Python oracle on every stored fact table, and the vectors reach lend, resume and keep",()=>{
 for(const row of fixture.rules)expect(hostHolderLendActionV1(row.facts,()=>row.facts.childless),JSON.stringify(row.facts)).toBe(row.expect as "lend");
 expect(fixture.coverage.lend).toBeGreaterThan(10);expect(fixture.coverage.resume).toBeGreaterThan(10);expect(fixture.coverage.keep).toBeGreaterThan(100);
});

test("The children are read only when the rule needs them: a holder that retains its reservation never lists its children",()=>{
 let asked=0;
 const retained={lent:false,retained:true,own:0,treeSince:0,at:100000,sinceMs:60000,lendAfterMs:30000,rebuildBooked:false};
 expect(hostHolderLendActionV1({...retained,own:50000},()=>{asked++;return true;})).toBe("keep");
 expect(hostHolderLendActionV1({...retained,lent:true,own:50000},()=>{asked++;return true;})).toBe("resume");
 expect(asked).toBe(0);
 expect(hostHolderLendActionV1({...retained,retained:false,own:50000},()=>{asked++;return true;})).toBe("lend");
 expect(asked).toBe(1);
});

test("The tree walk equals the Python oracle on every stored tree",()=>{
 for(const row of fixture.trees){
  const children=new Map(Object.entries(row.children).map(([pid,kids])=>[Number(pid),kids as number[]])),markers=new Map(Object.entries(row.markers).map(([pid,since])=>[Number(pid),since as number]));
  expect(hostTreeWaitsV1(children,row.root,markers),row.name).toBe(row.expect);
 }
 expect(fixture.coverage.waiting).toBeGreaterThan(50);
});
