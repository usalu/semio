import { test,expect } from "bun:test";
import { readFile,mkdir,mkdtemp,writeFile,rm } from "node:fs/promises";
import { resolve,join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated");
const scenario=resolve("🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🏗️ifc/🔣️.json");
const oracle=join(import.meta.dirname,"ifc-browser-wall-oracle.mjs");
const library=join(generated,"web-ifc-proof");
async function run(path:string) {
 const process=Bun.spawn(["repo","tools","exec","--light","node","--",oracle,scenario,path,library],{stdout:"pipe",stderr:"pipe"});
 const [output,errors,code]=await Promise.all([new Response(process.stdout).text(),new Response(process.stderr).text(),process.exited]);
 return {output,errors,code};
}
test("native browser wall oracle validates a pinned extracted WebIFC package and rejects unexpected bytes",async()=>{
 const plan=JSON.parse(await readFile(scenario,"utf8"));
 const source=await readFile(plan.sample,"utf8");
 const edited=source.replace("'"+plan.wall.originalName+"'","'"+plan.wall.editedName+"'");
 expect(edited).not.toBe(source);
 await mkdir(generated,{recursive:true});
 const directory=await mkdtemp(join(generated,"native-wall-oracle-control-"));
 try {
  const valid=join(directory,"valid.ifc"),wrong=join(directory,"wrong.ifc");
  await writeFile(valid,edited);await writeFile(wrong,source);
  const proof=await run(valid);
  expect(proof.errors).toBe("");
  expect(proof.code).toBe(0);
  expect(proof.output).toContain('"triangles":12');
  const refusal=await run(wrong);
  expect(refusal.code).not.toBe(0);
  expect(refusal.errors).toContain("AssertionError");
 } finally {await rm(directory,{recursive:true,force:true});}
},15000);
