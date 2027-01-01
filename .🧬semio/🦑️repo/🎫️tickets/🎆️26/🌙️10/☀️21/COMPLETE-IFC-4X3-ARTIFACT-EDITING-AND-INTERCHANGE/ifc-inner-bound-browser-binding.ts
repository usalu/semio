/** 🧪 Verifies that both native previews keep the authored through-hole open. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";
const root=import.meta.dirname;
plugin({name:"authenticated-inner-bound-journey",setup(builder){
 builder.onLoad({filter:/ifc-reentrant-shell-preview-browser[.]test[.]ts$/u},async({path})=>{
  if(path!==resolve(root,"ifc-reentrant-shell-preview-browser.test.ts"))return;
  let source=await Bun.file(path).text();
  assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"),"1a58875c0bf9ab298d15ce33669742f2e013e4f78d8b7ba4564204dfdce7df7b");
  const once=(from:string,to:string)=>{
   assert.equal(source.split(from).length,2,path);
   source=source.replace(from,()=>to);
  };
  once('import {makeReentrantShellFixture} from "./ifc-reentrant-shell-fixture.ts";','import {makeInnerBoundShellFixture as makeReentrantShellFixture} from "./ifc-inner-bound-shell-fixture.ts";');
  once('a native reentrant IFC shell retains its notch in placed and type views','authored IFC inner bounds keep the through-hole open in placed and type views');
  once('"reentrant-shell.ifc"','"inner-bound-shell.ifc"');
  once('return [.25,.75].flatMap(y=>[.25,.75].map(x=>painted(Math.round(left+x*(right-left)),Math.round(top+y*(bottom-top)))));',
   'const outer=[.25,.75].flatMap(y=>[.25,.75].map(x=>painted(Math.round(left+x*(right-left)),Math.round(top+y*(bottom-top)))));\n  return [...outer,painted(Math.round((left+right)/2),Math.round((top+bottom)/2))];');
  once('expect(model).toHaveLength(4);\n   expect(model.filter(Boolean)).toHaveLength(3);','expect(model).toEqual([true,true,true,true,false]);');
  once('expect(type).toHaveLength(4);\n   expect(type.filter(Boolean)).toHaveLength(3);','expect(type).toEqual([true,true,true,true,false]);');
  return {contents:source,loader:"ts",resolveDir:root};
 });
}});
