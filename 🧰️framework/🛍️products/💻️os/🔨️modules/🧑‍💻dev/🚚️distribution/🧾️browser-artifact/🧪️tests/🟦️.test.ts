import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {browserArtifactRecordV1} from "../🟦️.ts";

test("published browser generation has a bounded interoperable receipt",()=>{
 const encoded=browserArtifactRecordV1(fixture.generation),record=JSON.parse(encoded),validate=new Ajv().compile(schema);
 expect(validate(record)).toBe(true);expect(record.browserArtifact).toEqual({version:1,...fixture.generation});
 expect(createHash("sha256").update(fixture.source).digest("hex")).toBe(record.browserArtifact.files[0].sha256);
 expect(validate({...record,browserArtifact:{...record.browserArtifact,version:2}})).toBe(false);
});
