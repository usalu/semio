/** 🧪 Verifies receipt-normalized fingerprint states without writing source files. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
const script=resolve(import.meta.dirname,"ifc-r372-normalized-registry.ts");
const expected="0befc9e58cb12da8ec9a28ce4e6d6d8468b167fedbd582351c30bc14ee783766";
async function simulate(state:string){const child=Bun.spawn(["repo","tools","exec","--light","bun","--",script,"--simulate",state],{stdout:"pipe",stderr:"pipe"});const [out,err,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);return {out,err,code};}
test("normalizes only authenticated target postimages and retains unrelated inputs",async()=>{for(const state of ["before","after","mixed"]){const result=await simulate(state);expect(result.code).toBe(0);expect(result.out).toContain(expected);}const unrelated=await simulate("unrelated");expect(unrelated.code).toBe(0);expect(unrelated.out).not.toContain(expected);const target=await simulate("bad-target");expect(target.code).not.toBe(0);expect(target.out+target.err).toContain("Changed target source");},30000);
