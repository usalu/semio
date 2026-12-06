import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {runtimeParseJsoncV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import manifests from "../🧫️fixtures/📦️codegen-manifest/🔣️.json" with {type:"json"};
import {parseBrowserActorCodegenManifest} from "../../📜️script.ts";

test("closed actor toolchain agrees with the actual managed Bun lock",()=>{
 expect(new Ajv().validate({type:"object",required:["version","packages","runtime","policy"],additionalProperties:false,properties:{version:{const:1},packages:{type:"array",minItems:4,maxItems:4},runtime:{type:"string"},policy:{type:"string"}}},fixture)).toBe(true);
 const policy=(schema.$defs as any).BrowserActorToolchain.const,lock=runtimeParseJsoncV1(readFileSync("bun.lock","utf8")) as any,manifest=JSON.parse(readFileSync("package.json","utf8")),db=new Database(":memory:");try{
  expect(policy.packages).toEqual(fixture.packages);expect(policy.runtime).toBe(fixture.runtime);expect(policy.policy).toBe(fixture.policy);
  for(const row of fixture.packages){const actual=lock.packages[row.name];expect(actual[0]).toBe(`${row.name}@${row.version}`);const oracle=db.query("select json_extract(?1,'$[0]') = ?2").values(JSON.stringify(actual),`${row.name}@${row.version}`)[0]![0];expect(Boolean(oracle)).toBe(true);}
  expect(manifest.packageManager).toBe(policy.runtime);
 }finally{db.close();}
});

test("the actor resolver selects the locked package manifests",()=>{
 const entries=["@bytecodealliance/jco/component","@bytecodealliance/jco-transpile/component","@bytecodealliance/preview2-shim/io","typescript"];
 for(const [index,entry] of entries.entries()){
  let directory=dirname(fileURLToPath(import.meta.resolve(entry)));
  for(let depth=0;depth<4;depth++,directory=dirname(directory)){
   const path=join(directory,"package.json");if(!Bun.file(path).size)continue;
   const manifest=JSON.parse(readFileSync(path,"utf8"));if(manifest.name!==fixture.packages[index]!.name)continue;
   expect(manifest.version).toBe(fixture.packages[index]!.version);directory="";break;
  }
  expect(directory).toBe("");
 }
});

test("generated manifest agrees with the independent schema validator",()=>{
 const ajv=new Ajv({strict:true});ajv.addSchema(schema);const validate=ajv.getSchema(`${schema.$id}#/$defs/CodegenManifestV1`)!;
 expect(validate(manifests.valid)).toBe(true);expect(parseBrowserActorCodegenManifest(manifests.valid)).toEqual(manifests.valid);
 for(const [index,change] of manifests.denied.entries()){const value={...manifests.valid,...change};if(index<4)expect(validate(value)).toBe(false);expect(()=>parseBrowserActorCodegenManifest(value)).toThrow();}
});
