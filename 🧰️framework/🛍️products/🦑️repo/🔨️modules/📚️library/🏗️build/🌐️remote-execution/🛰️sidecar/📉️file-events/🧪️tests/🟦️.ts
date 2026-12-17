import{expect,test}from"bun:test";
import schema from"../🧬️schema/🔣️.json";
import priority from"../../🪜️priority/🧬️schema/🔣️.json";
import{sidecarFileEventGateV1,sidecarFileEventRowV1}from"../🟦️.ts";
const policy=schema.definitions.Policy.const;
test("every role and service of the priority schema declares a positive file-event budget, and no budget names an unknown role",()=>{
 expect(Object.keys(policy.roles).sort()).toEqual(Object.keys(priority.definitions.Roles.const).sort());
 expect(Object.keys(policy.services).sort()).toEqual(Object.keys(priority.definitions.Services.const).sort());
 for(const value of[...Object.values(policy.roles),...Object.values(policy.services)]){expect(Number.isInteger(value)&&value>0).toBe(true);}
 expect(sidecarFileEventRowV1("role","ready")).toBe(policy.roles.ready);expect(sidecarFileEventRowV1("service","replica")).toBe(policy.services.replica);
 expect(()=>sidecarFileEventRowV1("role","unknown")).toThrow();
});
test("a role gate allows its declared budget per window, then only one write per floor",()=>{
 let at=0;const gate=sidecarFileEventGateV1("role","cache",()=>at),allowed:boolean[]=[];
 for(let step=0;step<200;step++){at+=500;allowed.push(gate.allow(3));}
 const perWindow=Math.floor(policy.roles.cache/3);
 expect(allowed.slice(0,perWindow).every(Boolean)).toBe(true);
 expect(allowed.filter(Boolean).length).toBeGreaterThanOrEqual(perWindow);expect(allowed.filter(Boolean).length).toBeLessThan(allowed.length/2);
});
