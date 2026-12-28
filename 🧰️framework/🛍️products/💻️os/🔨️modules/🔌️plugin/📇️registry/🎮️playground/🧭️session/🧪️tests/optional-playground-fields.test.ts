import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./optional-playground-fields.json" with {type:"json"};
import {parsePlaygroundBlock} from "../../🔎️discovery/🟦️.ts";
import {parseProjectedPlaygroundV1} from "../../../📖️catalog-view/🟦️.ts";
import {playgroundSessionPublicationV1} from "../🟦️.ts";
import {readScriptProcessJsonV1} from "../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/📥️json/🟦️.ts";

test("playground optional metadata stays absent or retains authored values through publication",()=>{
 const valid=new Ajv({strict:true}).compile({type:"object",required:["version","cases"],additionalProperties:false,properties:{version:{const:1},cases:{type:"array",minItems:2,items:{type:"object",required:["name","block","expected"],additionalProperties:false,properties:{name:{type:"string"},block:{type:"string"},expected:{type:"object"}}}}}});
 expect(valid(fixture)).toBe(true);
 using db=new Database(":memory:");
 for(const item of fixture.cases){
  const row=parsePlaygroundBlock(item.block,"alpha","crate/a")!;
  expect(row).toBeDefined();
  const expected=item.expected as Record<string,string>;
  for(const key of ["brand","devContribution","compositionConfigPath","distDir"]){
   expect(Object.hasOwn(row,key),item.name+":"+key).toBe(Object.hasOwn(expected,key));
   if(Object.hasOwn(expected,key))expect((row as unknown as Record<string,unknown>)[key]).toBe(expected[key]);
  }
  const projection={entries:[],playgrounds:[parseProjectedPlaygroundV1(row)]};
  expect(()=>readScriptProcessJsonV1({projection})).not.toThrow();
  const files=playgroundSessionPublicationV1("demo",projection);
  const bytes=files.find(file=>file.path==="🎠️playgrounds.json")!.text;
  const query="select json_type(?1, '$[0].brand') brand, json_extract(?1, '$[0].brand') brand_value, json_type(?1, '$[0].distDir') dist, json_extract(?1, '$[0].distDir') dist_value";
  const result=db.query(query).get(bytes) as {brand:string|null;brand_value:string|null;dist:string|null;dist_value:string|null};
  expect(result.brand).toBe(expected.brand===undefined?null:"text");expect(result.brand_value).toBe(expected.brand??null);
  expect(result.dist).toBe(expected.distDir===undefined?null:"text");expect(result.dist_value).toBe(expected.distDir??null);
  for(const key of ["devContribution","compositionConfigPath"]){const fact=db.query("select json_type(?1, ?2) type, json_extract(?1, ?2) value").get(bytes,"$[0]."+key) as {type:string|null;value:string|null};expect(fact.type).toBe(expected[key]===undefined?null:"text");expect(fact.value).toBe(expected[key]??null);}
 }
 const row=parsePlaygroundBlock(fixture.cases[0]!.block,"alpha","crate/a")!;
 expect(()=>readScriptProcessJsonV1({projection:{entries:[],playgrounds:[{...row,brand:undefined,distDir:undefined}]}})).toThrow("Bounded plain original Script capability JSON required");
});
