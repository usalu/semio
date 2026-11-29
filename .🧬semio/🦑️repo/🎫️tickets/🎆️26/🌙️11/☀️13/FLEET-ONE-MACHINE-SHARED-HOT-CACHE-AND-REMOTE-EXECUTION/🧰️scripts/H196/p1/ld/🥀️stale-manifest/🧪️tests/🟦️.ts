import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readBuildOwnerRegistryV1} from "../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import {vanishedOwnerRootsV1} from "../../🧭️registry-follow/🟦️.ts";
import {registryFaultTextV1} from "../../🧭️registry-follow/🟦️.ts";
import {staleOwnerManifestFailureV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Raised={code?:string;path?:string;message:string;cause?:Raised};
const raise=(value:Raised):Error=>Object.assign(new Error(value.message,value.cause===undefined?undefined:{cause:raise(value.cause)}),{...value.code===undefined?{}:{code:value.code},...value.path===undefined?{}:{path:value.path}});

test("the stale owner manifest cases satisfy their schema",()=>{
  const oracle=new Ajv({strict:false}).compile(schema);
  expect(oracle(fixture),JSON.stringify(oracle.errors)).toBe(true);
});

for(const row of fixture.cases)test(`stale owner manifest: ${row.name}`,()=>{
  const registry=readBuildOwnerRegistryV1({version:1,owners:row.owners.map(owner=>({packages:[],...owner})),catalogProviders:[]});
  const failure=staleOwnerManifestFailureV1(raise(row.error as Raised),{root:row.workspace,registry,owner:row.observed});
  if(row.expected===null){expect(failure).toBeUndefined();return;}
  expect(failure?.message).toBe(row.expected.message);
  expect((failure as Error&{code:string}).code).toBe(row.expected.code);
  expect(registryFaultTextV1(failure!)).toBe(row.expected.message);
  expect(vanishedOwnerRootsV1(failure!.message)).toEqual(row.expected.roots);
});
