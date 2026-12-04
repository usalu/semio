import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import {readBuildOwnerRegistryV1} from "../../🟦️.ts";
import {buildGraphGenerationIdentityV1} from "../../../🏷️retention/🟦️.ts";
import laws from "../../../../🧬️schema/📋️owners.json";
import schema from "./🧬️.json";
import vectors from "./🔣️.json";

test("the complete registry and ordered provider identity agree with the neutral roster",()=>{
 const ajv=new Ajv({strict:false,unicodeRegExp:true});
 expect(ajv.compile(schema)(vectors)).toBe(true);
 const shape=ajv.compile(laws);
 for(const row of vectors){
  const read=()=>readBuildOwnerRegistryV1(row.registry);
  if(row.digest===null){
   expect(read,row.id).toThrow();
   continue;
  }
  expect(shape(row.registry),row.id).toBe(true);
  const registry=read();
  const providers=registry.catalogProviders.map(provider=>[provider.ownerRoot,provider.sourcePath]);
  expect(createHash("sha256").update(JSON.stringify(["graph-generations-v4",providers])).digest("hex"),row.id).toBe(row.digest);
  expect(buildGraphGenerationIdentityV1(registry),row.id).toBe(row.digest);
 }
});
