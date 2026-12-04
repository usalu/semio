import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/";
const policy=JSON.parse(readFileSync(base+"🔣️policy.json","utf8")),schema=JSON.parse(readFileSync(base+"🧬️schema/🔣️.json","utf8"));
const identity={manifest:"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml",packageName:"semio-s-artifact-stdio-xlsx-base-mutations",target:"semio_s_artifact_stdio_xlsx_base_mutations",kind:"library"};
test("the exact mutation library has a finite individually governed source budget",()=>{
 const value=policy.storage.sourceBoundary,validate=new Ajv({strict:false}).compile(schema.properties.storage.properties.sourceBoundary),db=new Database(":memory:");
 try{
  expect(validate(value),JSON.stringify(validate.errors)).toBe(true);
  expect(effectiveCargoSourceBoundaryV1(value,null,identity)).toEqual({version:1,maxSourceBytes:294912,maxSourceFiles:32,maxActiveLines:4000});
  expect(effectiveCargoSourceBoundaryV1(value,null,{...identity,target:identity.target+"_other"})).toEqual({version:1,maxSourceBytes:262144,maxSourceFiles:32,maxActiveLines:4000});
  expect((db.query("select count(*) n from json_each(?1,'$.unitLimits') where json_extract(value,'$.manifest')=?2 and json_extract(value,'$.packageName')=?3 and json_extract(value,'$.target')=?4 and json_extract(value,'$.kind')=?5 and json_extract(value,'$.maxSourceBytes')=294912").get(JSON.stringify(value),identity.manifest,identity.packageName,identity.target,identity.kind) as {n:number}).n).toBe(1);
 }finally{db.close();}
});
