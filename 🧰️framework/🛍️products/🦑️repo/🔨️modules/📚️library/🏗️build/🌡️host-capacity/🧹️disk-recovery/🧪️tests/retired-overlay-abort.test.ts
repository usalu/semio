import {test,expect} from "bun:test";
import Ajv from "ajv";
import {realDiskWritersV1} from "../🔌️real/🟦️.ts";
import fixture from "./retired-overlay-abort.json" with {type:"json"};

test("retired overlay collector respects cancellation before any filesystem work",async()=>{
 expect(new Ajv().validate({type:"object",required:["collector","reason"],properties:{collector:{const:"retired-overlay-volume"},reason:{type:"string"}},additionalProperties:false},fixture)).toBe(true);
 const root=process.cwd(),writer=realDiskWritersV1({workspace:root,home:root,tmp:root,uid:0,environment:{}}).find(item=>item.row.id===fixture.collector);expect(writer?.collect).toBeDefined();const abort=new AbortController();abort.abort(Error(fixture.reason));await expect(writer!.collect!({needBytes:1,signal:abort.signal})).rejects.toThrow(fixture.reason);
});
