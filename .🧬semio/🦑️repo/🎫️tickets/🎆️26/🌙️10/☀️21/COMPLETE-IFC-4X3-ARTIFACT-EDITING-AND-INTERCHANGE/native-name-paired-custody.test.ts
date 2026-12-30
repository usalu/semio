import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./native-name-paired-custody-cases.json";
import {PairCustody} from "./native-name-paired-custody.ts";
test("paired admission preserves original identities and pays terminal release",()=>{
 for(const c of cases){
  const tree={},donor={},owner=new PairCustody(tree,donor);const ok=owner.commit(c.capacity);
  expect(ok,c.id).toBe(c.capacity>=8);
  const pair=ok?owner.owned:owner.source;expect(pair?.tree,c.id).toBe(tree);expect(pair?.donor,c.id).toBe(donor);
  if(c.terminal!=="none"){expect(owner.beginClose()).toBe(true);owner.retire(c.releaseGrant??0);}
  expect(owner.treeRemaining,c.id).toBe(c.treeRemaining);expect(owner.donorRemaining,c.id).toBe(c.donorRemaining);
  expect(owner.capacityRetained,c.id).toBe(c.capacityRetained);expect(owner.releaseSpent,c.id).toBe(c.releaseSpent);expect(owner.phase,c.id).toBe(c.phase);
 }
});
test("sqlite independently computes bounded release amounts",()=>{
 const db=new Database(":memory:");
 const q=db.query(`WITH x AS (SELECT ?1 capacity,?2 terminal,?3 grantbytes), y AS (SELECT *, CASE WHEN capacity>=8 AND terminal<>'none' THEN min(5,grantbytes) ELSE 0 END treepaid FROM x), z AS (SELECT *, CASE WHEN capacity>=8 AND terminal<>'none' THEN min(3,max(0,grantbytes-treepaid)) ELSE 0 END donorpaid FROM y), w AS (SELECT *, CASE WHEN capacity>=8 AND terminal<>'none' AND grantbytes-treepaid-donorpaid>=8 AND treepaid=5 AND donorpaid=3 THEN 8 ELSE 0 END shellpaid FROM z) SELECT 5-treepaid treeRemaining,3-donorpaid donorRemaining, CASE WHEN capacity>=8 THEN 8-shellpaid ELSE 0 END capacityRetained,treepaid+donorpaid+shellpaid releaseSpent,CASE WHEN capacity<8 THEN 'unadmitted' WHEN terminal='none' THEN 'owned' WHEN shellpaid=8 THEN 'closed' ELSE 'closing' END phase FROM w`);
 for(const c of cases)expect(q.get(c.capacity,c.terminal,c.releaseGrant??0),c.id).toEqual({treeRemaining:c.treeRemaining,donorRemaining:c.donorRemaining,capacityRetained:c.capacityRetained,releaseSpent:c.releaseSpent,phase:c.phase});
 db.close();
});

test("partial turns retain exact owners until funded shell release",()=>{
 const tree={},donor={},owner=new PairCustody(tree,donor);expect(owner.commit(8)).toBe(true);expect(owner.beginClose()).toBe(true);
 for(const grant of [2,1,5,7])owner.retire(grant);
 expect(owner.phase).toBe("closing");expect(owner.owned?.tree).toBe(tree);expect(owner.owned?.donor).toBe(donor);expect(owner.releaseSpent).toBe(8);
 owner.retire(8);expect(owner.phase).toBe("closed");expect(owner.owned).toBeNull();expect(owner.releaseSpent).toBe(16);
});
