/** 🧪 Keeps native source-role cases separate from shared worker and browser test state. */
import {expect, test} from "bun:test";
import {join} from "node:path";
import type {IsolatedWireRoleFile} from "./ifc-wire-role-isolated.test.ts";

const cases:IsolatedWireRoleFile="ifc-wire-role-isolated.test.ts";
test("native and renumbered AdvancedBrep source proofs pass under an isolated runtime",async()=>{
  const process=Bun.spawn(["repo","tools","exec","--light","bun","--","test",join(import.meta.dirname,cases)],{
    stdout:"pipe",stderr:"pipe",
  });
  const deadline=setTimeout(()=>process.kill("SIGKILL"),15000);
  try{
    const [exit,stdout,stderr]=await Promise.all([
      process.exited,new Response(process.stdout).text(),new Response(process.stderr).text(),
    ]);
    const result=stdout+"\n"+stderr;
    expect(exit,result).toBe(0);
    expect(result).toMatch(/^\s*2 pass\s*$/mu);
    expect(result).toMatch(/^\s*0 fail\s*$/mu);
    expect(result).toMatch(/^\s*23 expect\(\) calls\s*$/mu);
    expect(result).toMatch(/^Ran 2 tests across 1 file\./mu);
  }finally{clearTimeout(deadline);}
},20000);
