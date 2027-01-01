/** 🧪 Cancels the retained two-solid journey during its remaining exact literal pass. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";

const testPath=resolve(import.meta.dirname,"ifc-distinct-solid-preview.test.ts");
plugin({name:"owned IFC cancellation stage",setup(build){
 build.onLoad({filter:/ifc-distinct-solid-preview[.]test[.]ts$/u},async({path})=>{
  if(path!==testPath)return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"bf04538e53b9c32792fc609a5f9650aa8c845a164632587beaaff47fe666eae3");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,from);
   source=source.replace(from,()=>to);
  };
  once("&&++passes===3)","&&++passes===2)");
  once("expect(passes).toBe(3);","expect(passes).toBe(2);");
  return {contents:source,loader:"ts",resolveDir:import.meta.dirname};
 });
}});
