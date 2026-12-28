import {test,expect} from "bun:test";
import {readFileSync,readdirSync} from "node:fs";
import Ajv from "ajv";
import fixtures from "./serializer-ids.json" with {type:"json"};
test("drawing owned serializer identities are exact distinct routes",()=>{
 const oracle=new Ajv().compile({type:"array",minItems:7,maxItems:7,uniqueItems:true,items:{type:"object",additionalProperties:false,required:["format","id"],properties:{format:{enum:["PNG","SVG","DXF","DWG","TXT","JSON","PDF"]},id:{type:"string",pattern:"^s\\.draw\\.drawing/1/\\*->s\\.stdio\\.[a-z]+/[^/]+/\\*$"}}}});
 expect(oracle(fixtures)).toBe(true);expect(new Set(fixtures.map(x=>x.id)).size).toBe(7);
 const drawing=readFileSync(new URL("../../../../🧬️schema/🦀️.rs",import.meta.url),"utf8");expect(drawing).toContain("artifact_kind: \"s.draw.drawing\", standard: semio_framework_artifact_reference::StandardId(\"1\"), subset: semio_framework_artifact_reference::SubsetId::ANY");
 const walk=(dir:URL):string[]=>readdirSync(dir,{withFileTypes:true}).flatMap(entry=>{const url=new URL(entry.name+(entry.isDirectory()?"/":""),dir);return entry.isDirectory()?walk(url):entry.name==="🦀️.rs"?[readFileSync(url,"utf8")]:[];});
 const owners=walk(new URL("../../🧵️serializers/",import.meta.url));
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");
 for(const {format,id} of fixtures){
  const [,artifact,standard]=id.match(/->([^/]+)\/([^/]+)\/\*$/)!;
  const dialect=`pub const ${format}_DIALECT: Dialect = Dialect { artifact_kind: "${artifact}", standard: StandardId("${standard}"), subset: SubsetId::ANY }`;
  const matchingOwners=owners.filter(owner=>owner.includes(dialect));
  expect(matchingOwners).toHaveLength(1);
  expect(matchingOwners[0]).toContain(`= Some(crate::owned::${format}_FACTORY);`);
  const name=format.toLowerCase();
  expect(source).toContain(`pub const ${format}_FACTORY:OwnedSerializerFactory=OwnedSerializerFactory{demand:${name}_demand,admit:${name}_admit}`);
 }
});
