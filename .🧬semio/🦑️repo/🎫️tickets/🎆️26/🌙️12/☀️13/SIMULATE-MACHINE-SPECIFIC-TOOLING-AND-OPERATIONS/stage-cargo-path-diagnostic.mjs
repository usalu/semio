import assert from 'node:assert/strict';
const base='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/',paths=base+'📏️paths/🟦️.ts',catalog=base+'📖️texts/🔣️.json',tests=base+'📏️paths/🧪️tests/🟦️.ts';
const read=p=>Bun.file(p).text(),[a,b,c]=await Promise.all([paths,catalog,tests].map(read));
const once=(s,x,y)=>{assert.equal(s.split(x).length,2,x);return s.replace(x,()=>y)};
const guard=' for(const unit of units)for(const path of cargoCompilerOutputPathsV1(buildDirectory,unit))requireMaterializedPathV1(path);';
const changed=once(a,guard,` for(const unit of units)for(const path of cargoCompilerOutputPathsV1(buildDirectory,unit))try{requireMaterializedPathV1(path)}catch(error){
  if(typeof error==="object"&&error!==null&&"key" in error&&error.key==="process.leases.materialized-absolute-path-exceeds-256-characters"&&path.length>256&&!path.includes("\\0"))throw refuseNativeBuildV1("invalid","paths.cargo-output-exceeds-physical-limit",{packageName:unit.packageName,crateName:unit.crateName,count:path.length});
  throw error;
 }`);
const obj=JSON.parse(b);assert(!obj.messages['paths.cargo-output-exceeds-physical-limit']);obj.messages['paths.cargo-output-exceeds-physical-limit']={en:'Cargo compiler output for package {packageName}, crate {crateName} is {count} UTF-16 code units long; the physical limit is 256.',de:'Die Cargo-Compiler-Ausgabe für Paket {packageName}, Crate {crateName} ist {count} UTF-16-Codeeinheiten lang; die physische Grenze beträgt 256.'};const catalogAfter=JSON.stringify(obj,null,2)+'\n';
const anchor=' expect(()=>requireCargoCompilerOutputPathsV1(posix.join("/workspace/semio",".🧬semio/🦑️repo/⚡️cache/rust/fixed/m/u/l",fixture.lane,"b"),[{...unit,packageName:"short",crateName:"short"},unit])).toThrow();';
const replacement=` const build=posix.join("/workspace/semio",".🧬semio/🦑️repo/⚡️cache/rust/fixed/m/u/l",fixture.lane,"b");
 const first=cargoCompilerOutputPathsV1(build,unit).find(path=>path.length>fixture.maximumUnits)!;
 try{requireCargoCompilerOutputPathsV1(build,[{...unit,packageName:"short",crateName:"short"},unit]);throw Error("expected refusal");}catch(error){
  expect(error).toMatchObject({code:"invalid",key:"native-build.paths.cargo-output-exceeds-physical-limit",values:{packageName:unit.packageName,crateName:unit.crateName,count:first.length}});
  expect(JSON.stringify(error)).not.toContain(build);
 }`;
const testAfter=once(c,anchor,replacement).replace('import {test,expect} from "bun:test";','import {test,expect} from "bun:test";\nimport {errorTextV1} from "../../../../🏗️build/🗣️language/🚨️error/🟦️.ts";').replace('  expect(JSON.stringify(error)).not.toContain(build);','  for(const language of ["en","de"]){const text=errorTextV1(error,language);expect(text).toContain(unit.packageName);expect(text).toContain(unit.crateName);expect(text).toContain(String(first.length));expect(text).not.toContain(build)}\n  expect(String(error)).not.toContain(build);');
export const plannedEdits=[[paths,a,changed],[catalog,b,catalogAfter],[tests,c,testAfter]];console.log('Compiler output refusal staged with package, crate and UTF-16 count.');
