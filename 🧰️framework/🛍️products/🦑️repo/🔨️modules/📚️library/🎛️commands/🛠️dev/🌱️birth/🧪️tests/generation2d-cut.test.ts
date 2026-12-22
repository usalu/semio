import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./generation2d-cut.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {rootDevPlaygroundRequestV1} from "../📨️playground-request/🟦️.ts";

test("Generation2D React source-cut requests agree with independent JSON Schema validation",()=>{
 const validate=new Ajv({strict:false}).compile({...schema.$defs.PlaygroundRequest,$defs:schema.$defs});
 for(const row of fixture.cases){
  const flag=row.tail.at(-1)!,digest=flag.startsWith("--source-cut=")?flag.slice(13):undefined,pin=row.tail[0]==="--published-emitter"?row.tail[1]:undefined;
  const request={variant:"generation2d",renderer:row.renderer,profile:row.profile,sourceCut:true,...digest?{sourceCutDigest:digest}:{},...pin?{publishedEmitter:pin}:{},...row.tail.includes("--serve-existing")?{serveExisting:true}:{},...row.tail.includes("--fresh-lane")?{freshLane:true}:{}};
  expect(validate(request),JSON.stringify(row)).toBe(row.valid);
  const actual=rootDevPlaygroundRequestV1(["dev","playground","generation2d",row.renderer,row.profile,...row.tail]);
  expect(Boolean(actual),JSON.stringify(row)).toBe(row.valid);
  if(actual&&digest)expect(actual.sourceCutDigest).toBe(digest);
 }
});
