import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../📨️mcp/🔣️.json";
import cases from "./mcp-model-birth.json";
import {rootDevMcpModelBuildRequestV1,rootDevMcpModelSourceDigestV1,rootDevMcpModelConfigurationV1} from "../🟦️.ts";

test("finite model request has closed bounded selection",()=>{
 const validate=new Ajv().compile(schema.$defs.McpModelBuildRequest),db=new Database(":memory:");
 try{for(const row of cases){const words=row.argv;const prefix=db.query("select json_array_length(?1)=6 and json_extract(?1,?2)=?3 and json_extract(?1,?4)=?5 and json_extract(?1,?6)=?7 and json_extract(?1,?8)=?9 and json_extract(?1,?10)=?11 as valid").get(JSON.stringify(words),"$[0]","dev","$[1]","mcp","$[2]","build","$[3]","os","$[4]","--model") as {valid:number};const id=words[5];expect(Boolean(prefix.valid)&&validate({pluginId:id})).toBe(row.id!==null);expect(rootDevMcpModelBuildRequestV1(words)).toBe(row.id);}}finally{db.close();}
});
test("model configuration uses the actual configured semio catalog",()=>{const config=rootDevMcpModelConfigurationV1(process.cwd());expect(config.catalog.startsWith(process.cwd()+"/")).toBe(true);expect(config.catalogTarget).toContain(":");});

test("held model selection is exact and digest-bound",()=>{
 const validate=new Ajv().compile(schema.$defs.McpModelBuildRequest);
 const prefix=["dev","mcp","build","os","--model","note"],digest="a".repeat(64);
 for(const [suffix,valid] of [[[],true],[["--source-digest",digest],true],[["--source-digest","A".repeat(64)],false],[["--source-digest","../cut"],false],[["--source-digest",digest,"--help"],false],[["--source-root",digest],false]] as const){
  const args=[...prefix,...suffix], request=suffix.length===2?{pluginId:"note",sourceDigest:suffix[1]}:{pluginId:"note"};
  expect((suffix.length===0||suffix.length===2&&suffix[0]==="--source-digest")&&validate(request)).toBe(valid);
  expect(rootDevMcpModelBuildRequestV1(args)).toBe(valid?"note":null);
  expect(rootDevMcpModelSourceDigestV1(args)).toBe(valid&&suffix.length===2?digest:null);
 }
});
