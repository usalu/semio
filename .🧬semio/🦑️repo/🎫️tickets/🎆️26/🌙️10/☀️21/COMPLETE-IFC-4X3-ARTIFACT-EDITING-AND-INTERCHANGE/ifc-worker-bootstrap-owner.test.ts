import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("real worker handshake is opt-in and does not precede an earlier open",async()=>{
 const g=globalThis as any,previousPost=g.postMessage,previousOn=g.onmessage,messages:any[]=[];g.postMessage=(m:any)=>messages.push(m);
 try{
  await import(resolve(base,"edition-worker.ts"));expect(messages).toEqual([]);
  await g.onmessage({data:{kind:"detect-ready"}});expect(messages).toEqual([{kind:"detect-ready"}]);messages.length=0;
  const fixture=resolve(base,"../../../../🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📐️geometry/placed-extrusion.ifc"),source=new Blob([await readFile(fixture)]);
  await g.onmessage({data:{kind:"open",edition:"IFC2X3",source,preview:false,replay:[]}});
  expect(messages.some(m=>m.kind==="detect-ready")).toBe(false);expect(messages.at(-1)?.kind).toBe("opened");
 }finally{g.postMessage=previousPost;g.onmessage=previousOn;}
});
