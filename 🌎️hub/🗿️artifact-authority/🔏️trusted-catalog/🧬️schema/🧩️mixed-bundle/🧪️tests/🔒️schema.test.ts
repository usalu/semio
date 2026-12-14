import {test,expect} from "bun:test";
import Ajv from "ajv";
import {compileJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import catalog from "../../🔣️.json" with {type:"json"};
import transport from "../../🧩️group-transport/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import cases from "./🔣️schema-cases.json" with {type:"json"};

test("mixed bundle shapes are closed and independently validated",async()=>{
 const receipt=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json").json();
 const directory=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔣️.json").json();
 const ajv=new Ajv({strict:true});for(const schema of [catalog,transport,receipt,directory]){const value=structuredClone(schema);if(value.$id!==transport.$id)delete value.$ref;ajv.addSchema(value);}
 const external=ajv.compile({$ref:catalog.$id+"#/$defs/TrustedBundleMixedV1"}),internal=compileJsonSchemaSubset(catalog.$defs.TrustedBundleMixedV1,catalog,[transport,receipt,directory]);
 for(const row of cases.cases){const value=structuredClone(fixture.bundle),group=value.packages[0] as Record<string,any>;switch(row.id){case "missing-witness":delete group.releaseWitness;break;case "missing-evidence":delete group.groupEvidenceSha256;break;case "foreign-field":group.foreign=true;break;case "null-creation":group.creationTarget=null;break;case "unknown-creation-field":group.creationTarget={appId:"a",artifactKind:"b",artifactSchema:"c",foreign:true};break;case "invalid-group-cut":group.group.sourceCutDigest="bad";break;case "both-package-shapes":group.component=value.packages[1].component;break;case "wrong-version":value.schemaVersion=4;break;case "singleton-only":value.packages.splice(0,1);break;}
  expect(Boolean(external(value)),row.id).toBe(row.accepted);expect(internal.validate(value).length===0,row.id).toBe(row.accepted);
 }
});
