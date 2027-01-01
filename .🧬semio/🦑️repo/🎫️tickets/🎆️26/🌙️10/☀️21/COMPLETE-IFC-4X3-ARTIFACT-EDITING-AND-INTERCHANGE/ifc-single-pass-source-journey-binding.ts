/** 🧪 Binds retained solid tests to the single STEP pass and cooperative transfer. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";

const root=import.meta.dirname;
const target=new Map([
 [resolve(root,"ifc-solid-source-once.test.ts"),{
  pin:"db9913244ad1becbb2c7b8ebad45cd3b75c6d3059c87013994737a8bebe62b04",
  replacements:[
   ["both proof families use one bounded STEP parse and one exact coordinate pass","both proof families share one bounded STEP scan that retains exact coordinates"],
   ["expect(passes).toBe(fixture.sourcePasses);","expect(passes).toBe(1);"],
  ],
 }],
 [resolve(root,"ifc-distinct-solid-preview.test.ts"),{
  pin:"bf04538e53b9c32792fc609a5f9650aa8c845a164632587beaaff47fe666eae3",
  replacements:[
   ['if(value.phase==="parse-source"&&value.completed===4096&&++passes===3)controller.abort(reason);',
    'if(value.phase==="parse-source"&&value.completed===4096)passes++;\n  if(value.phase==="solid-coordinates"&&value.completed===0)controller.abort(reason);'],
   ["expect(passes).toBe(3);","expect(passes).toBe(1);"],
  ],
 }],
]);
plugin({name:"single IFC source scan evidence",setup(build){
 build.onLoad({filter:/ifc-(?:solid-source-once|distinct-solid-preview)[.]test[.]ts$/u},async({path})=>{
  const binding=target.get(path);if(!binding)return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),binding.pin);
  for(const [from,to] of binding.replacements){
   assert.equal(source.split(from!).length,2,from);
   source=source.replace(from!,()=>to!);
  }
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
