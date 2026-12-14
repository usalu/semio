import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import fixture from "./pdf-cut.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("PDF admits React prototype source cuts with exact retained digests",async()=>{
 const validate=new Ajv({strict:false}).compile({...schema.$defs.PlaygroundRequest,$defs:schema.$defs}),db=new Database(":memory:");
 try{for(const row of fixture.cases){const digest=row.flag.startsWith("--source-cut=")?row.flag.slice(13):undefined;const oracle=db.query("select ?1='react' and ?2='prototype' and (?3='--source-cut' or (substr(?3,1,13)='--source-cut=' and length(substr(?3,14))=64 and substr(?3,14) not glob '*[^0-9a-f]*')) as accepted").get(row.renderer,row.profile,row.flag) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(Boolean(rootDevPlaygroundRequestV1(["dev","playground","stdio-pdf-1-7",row.renderer,row.profile,row.flag]))).toBe(row.accepted);expect(Boolean(validate({variant:"stdio-pdf-1-7",renderer:row.renderer,profile:row.profile,sourceCut:true,...digest?{sourceCutDigest:digest}:{}}))).toBe(row.accepted);}}finally{db.close();}
 for(const tail of [["--source-cut=gis"],["--serve-existing","--source-cut"],["--published-emitter","a".repeat(64)+":"+"b".repeat(64)+":"+"c".repeat(64),"--source-cut"],["--fresh-lane","--source-cut"]])expect(rootDevPlaygroundRequestV1(["dev","playground","stdio-pdf-1-7","react","prototype",...tail])).toBeNull();
 const base=resolve("🧰️framework/🛍️products/💻️os/🔨️modules"),renderer=await import(resolve(base,"🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts")),emitter=await import(resolve(base,"🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts"));
 expect(renderer.preparedRendererRequestV1({variant:"stdio-pdf-1-7",renderer:"react",profile:"prototype",sourceCut:true})).toBe(true);
 expect(emitter.descriptorEmitterPreparedSelectionV1("prototype",false,"stdio-pdf-1-7")?.packages).toEqual(["semio-plugin-describe"]);
});
