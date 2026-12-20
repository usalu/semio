import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {readOriginalMediaAck} from "@semio-tech/framework-actor/shard-client/wire";

test("closed original media receipt has an independent schema oracle",()=>{const check=new Ajv({strict:false}).compile(schema);expect(check(fixture)).toBe(true);expect(check({...fixture,phase:"foreign"})).toBe(false);expect(check({...fixture,loan:{...fixture.loan,generation:"02"}})).toBe(false);});
test("receipt matches the full issued loan and step",()=>{const value={...fixture,owner:BigInt(fixture.owner),seq:BigInt(fixture.seq)},expected={...value,pageIndex:1};expect(readOriginalMediaAck({tag:"original-media-ack",val:value},expected)).toBe("accepted");expect(readOriginalMediaAck({tag:"idle"},expected)).toBeUndefined();for(const changed of [{...value,seq:5n},{...value,extent:4098},{...value,phase:"complete"},{...value,pageIndex:0},{...value,loan:{...value.loan,documentId:"foreign"}}])expect(()=>readOriginalMediaAck({tag:"original-media-ack",val:changed},expected)).toThrow();});
