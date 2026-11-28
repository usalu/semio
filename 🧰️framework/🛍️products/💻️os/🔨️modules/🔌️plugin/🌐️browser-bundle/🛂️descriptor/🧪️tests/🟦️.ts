import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {types} from "@bytecodealliance/jco";
import ts from "typescript";
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {ACTOR_COMPONENT_EXPORTS,finalizePluginDescriptor,parseActorComponentExports,readActorComponentWit} from "../🟦️.ts";

test("actor exports derive from the owned WIT and independent JCO types",async()=>{
 const wit=fileURLToPath(new URL("../../../🧬️schema",import.meta.url));
 const generated=await types(wit,{name:"actor-contract",worldName:"actor",instantiation:"async",asyncMode:"jspi"});
 const parsed=ts.createSourceFile("actor.d.ts",new TextDecoder().decode(generated["actor-contract.d.ts"]!),ts.ScriptTarget.Latest,true);
 const actor=parsed.statements.find((node)=>ts.isInterfaceDeclaration(node)&&node.name.text==="Actor") as ts.InterfaceDeclaration;
 const expected:Record<string,string[]>={};
 for(const member of actor.members){
  const name=member.name!.getText(parsed);if(!/^[a-z]+$/.test(name))continue;
  const source=ts.createSourceFile(name+".ts",new TextDecoder().decode(generated["interfaces/semio-framework-"+name+".d.ts"]!),ts.ScriptTarget.Latest,true);
  expected[name]=source.statements.filter(ts.isFunctionDeclaration).map(node=>node.name!.text);
 }
 expect(expected).toEqual(corpus.expected);
 expect(ACTOR_COMPONENT_EXPORTS).toEqual(expected);
 expect(parseActorComponentExports(readActorComponentWit(wit))).toEqual(expected);
});
const projection=(row:Readonly<Record<string,string[]|undefined>>):Record<string,string[]>=>{const present:Record<string,string[]>={};for(const [name,exports] of Object.entries(row))if(exports!==undefined)present[name]=exports;return present;};
for(const row of corpus.cases)test("actor WIT projection "+Object.keys(row.expected).join(","),()=>expect(parseActorComponentExports(row.source)).toEqual(projection(row.expected)));


test("catalog admission measures UTF-8 bytes and preserves compact descriptor contents", async () => {
  const { encodePackValue } = await import("../../../../../📦️packages/🟦️typescript/🟦️.ts");
  const { CATALOG_DESCRIPTOR_MAX_BYTES } = await import("../../../📇️registry/✅️catalog-verification/🟦️.ts");
  const descriptor = { manifest: { pluginId: "fixture" }, rows: Array.from({ length: 16_000 }, () => ({ text: "😀".repeat(60) })) };
  const prettyBytes = Buffer.byteLength(JSON.stringify(descriptor, null, 2) + "\n");
  expect(prettyBytes).toBeGreaterThan(CATALOG_DESCRIPTOR_MAX_BYTES);
  const output = finalizePluginDescriptor(encodePackValue(descriptor), "fixture");
  expect(Buffer.byteLength(output.json)).toBeLessThanOrEqual(CATALOG_DESCRIPTOR_MAX_BYTES);
  expect(JSON.parse(output.json)).toEqual(descriptor);
});
