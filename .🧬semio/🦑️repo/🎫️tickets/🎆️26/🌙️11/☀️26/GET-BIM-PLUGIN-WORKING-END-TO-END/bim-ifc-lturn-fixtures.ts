import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import spec from "./bim-ifc-lturn-spec.ts";
/** 🔏 Reads the exact fixture from the held candidate source. */
export async function readIfcLturnFixtureV1(root:string,fixture:typeof spec.fixtures[number]){
 const source=await readFile(join(root,spec.fixtureRoot,fixture.file),"utf8");
 assert.equal(Bun.SHA256.hash(source,"hex"),fixture.sha256,"Immutable IFC fixture differs");
 return source;
}
