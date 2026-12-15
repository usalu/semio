import {test,expect} from "bun:test";
import {signedLayoutFixtureChildArgumentsV1} from "../📨️playground-request/🟦️.ts";
import fixture from "./signed-layout-fixture.json" with {type:"json"};

test("the signed Layout fixture child is declared under the owned release launcher's own selection",()=>{
 const child=signedLayoutFixtureChildArgumentsV1();
 expect([...child]).toEqual(fixture.expected);
 expect(Object.isFrozen(child)).toBe(true);
 expect(child.join(" ")).toBe(fixture.expected.join(" "));
});
