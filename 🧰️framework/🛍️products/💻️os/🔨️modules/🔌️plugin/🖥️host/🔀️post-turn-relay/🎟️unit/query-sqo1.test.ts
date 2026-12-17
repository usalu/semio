import {test,expect} from "bun:test";
import fixture from "./query-sqo1.json";
import Ajv from "ajv";
import schema from "./query-sqo1.schema.json";
test("SQO1 independent big-endian wire",()=>{expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);const fields=[new TextEncoder().encode(fixture.document),new TextEncoder().encode(fixture.link),Uint8Array.from(fixture.pack),Uint8Array.from(fixture.spr)],header=new Uint8Array(20);header.set([83,81,79,49]);const view=new DataView(header.buffer);fields.forEach((v,i)=>view.setUint32(4+i*4,v.length,false));expect(Buffer.concat([header,...fields]).toString("hex")).toBe(fixture.payloadHex);});
