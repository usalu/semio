import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import rows from "./mf-source-fixture.json";
import {frozenWasmSourceEnvironmentV1} from "./🗑️generated/mf/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts";
test("frozen Wasm source matches selected snapshot before use",()=>{const db=new Database(":memory:");try{for(const r of rows){const root=r.root==="relative"?r.root:resolve("."+r.root),origin=resolve("."+r.origin);const oracle=db.query("select ?1 <> ?2 and ?3 = ?4 and ?5 as valid").get(root,origin,r.digest,r.expected,+(r.root!=="relative")) as {valid:number};expect(Boolean(oracle.valid)).toBe(r.valid);let value;try{value=frozenWasmSourceEnvironmentV1(origin,{sourceRoot:root,sourceDigest:r.digest},r.expected)}catch{}expect(Boolean(value)).toBe(r.valid);if(value)expect(JSON.parse(value.SEMIO_RUN_SOURCE)).toEqual({root,origin,digest:r.digest});}}finally{db.close()}});
