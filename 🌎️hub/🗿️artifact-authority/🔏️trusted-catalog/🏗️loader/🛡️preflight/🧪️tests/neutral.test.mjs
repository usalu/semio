import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};

test("independent oracle rejects an empty artifact kind",()=>{const validate=new Ajv({strict:true}).compile({type:"string",minLength:1});expect(validate(fixture.invalidArtifactKind)).toBe(fixture.accepted);});
