/** ⚖️ The finite issuer conserves a predecessor's unused stock and carried hold. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import law from "./🧫️fixtures/escrow-succession.json" with {type:"json"};
import schema from "../🧬️schema/escrow-succession.json" with {type:"json"};
import {KernelOriginalBootstrapStock} from "../🟦️.ts";
test("predecessor retirement and successor funding conserve finite stock",()=>{
 expect(new Ajv({strict:true}).compile(schema)(law)).toBe(true);const db=new Database(":memory:");try{const result=db.query("select ?1-?2 + ?3 + ?4 - ?5 - ?6 as pool, ?6-?4 as successorFresh, ?7+?5 as spent").get(law.pool,law.predecessor,law.predecessorFresh,law.predecessorHeld,law.successionCost,law.successor,law.priorSpend);expect(result).toEqual({pool:law.expectedPool,successorFresh:law.expectedSuccessorFresh,spent:law.expectedSpent});expect(db.query("select ?1+?2+?3+?4 as total").get(law.expectedPool,law.expectedSuccessorFresh,law.expectedHeld,law.expectedSpent)).toEqual({total:law.pool});expect(db.query("select ?1-?2+?3+?4-?5 as pool").get(law.pool,law.predecessor,law.predecessorFresh,law.predecessorHeld,law.successionCost)).toEqual({pool:law.expectedClosePool});expect(law.expectedClosePool+law.expectedSpent).toBe(law.pool);}finally{db.close()}
});
test("current issuer cannot pre-admit the successor from free pool alone",()=>{
 const resources=(value:number)=>({grant:{maximumItems:value,maximumCopyBytes:value,maximumCapacityBytes:value,maximumReleaseBytes:value,maximumDepth:1},fuel:value,maximumElapsedUs:1n});const owner=new KernelOriginalBootstrapStock({version:1,stock:resources(law.pool),operation:resources(law.predecessor)}),original=owner.admit();expect(owner.retainedRemaining.maximumCopyBytes).toBe(law.pool-law.predecessor);expect(()=>owner.succeed(original)).toThrow("kernel-resource-denied");expect(owner.retainedRemaining.maximumCopyBytes).toBe(law.pool-law.predecessor);expect(owner.fuelRemaining).toBe(law.pool-law.predecessor);expect(owner.liveSources).toBe(1);
});
