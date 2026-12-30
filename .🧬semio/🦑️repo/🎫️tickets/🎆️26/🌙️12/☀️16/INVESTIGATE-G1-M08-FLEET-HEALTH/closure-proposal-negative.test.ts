import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";

let loaded=false;
Bun.plugin({name:"closure-candidate-in-memory",setup(builder){
 builder.onLoad({filter:/🧱️attestation-support\/🟦️\.ts$/u,namespace:"file"},args=>{
  const source=readFileSync(args.path,"utf8"),before="for(const match of text.matchAll(specifier)){\n   const name=match[1]??match[2]??match[3]!;",after="for(const match of [...text.matchAll(specifier),...text.matchAll(readSpecifier)]){\n   const name=match[1]??match[2]??match[3]!;";
  if(source.split(before).length!==2)throw Error("candidate base changed");
  loaded=true;
  return {contents:source.replace(before,after),loader:"ts"};
 });
}});
await import("./closure-negative.test.ts");
test("closure candidate was loaded",()=>expect(loaded).toBe(true));
