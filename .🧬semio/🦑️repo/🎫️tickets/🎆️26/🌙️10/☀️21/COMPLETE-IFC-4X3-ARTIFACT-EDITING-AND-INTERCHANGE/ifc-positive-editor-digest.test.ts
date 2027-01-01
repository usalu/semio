/** 🧪 Compares browser-safe IFC source digest against the Node digest oracle. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {certifyIfcConvexOutward} from "./ifc-convex-outward.ts";
test("Web Crypto retains the exact authored UTF-8 SHA-256",async()=>{const source=await makePositiveSolidFixture(),result=await certifyIfcConvexOutward(source,48n);expect(result.admitted).toBe(true);expect(result.sourceHash).toBe(createHash("sha256").update(source).digest("hex"));});
