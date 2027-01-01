/** 🧪 Checks all strict sign quadrants and their exact Bernstein bounds. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {signedControlBounds} from "./ifc-authored-signed.ts";
import cases from "./ifc-authored-signed-cases.json";
import schema from "./ifc-authored-signed.schema.json";
test("strict signed controls preserve exact magnitude and reject zero or folds",()=>{
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 for(const row of cases.cases){const proof=signedControlBounds(row.derivatives.map(BigInt),row.separations.map(BigInt));expect<number[]>([proof.derivativeSign,proof.separationSign]).toEqual(row.signs);expect([String(proof.derivativeMin),String(proof.separationMin)]).toEqual(row.minima)}
 for(const pair of [[[1n,-1n],[1n]],[[1n,0n],[1n]],[[1n],[1n,-1n]],[[1n],[0n]],[[],[1n]]])expect(()=>signedControlBounds(pair[0]!,pair[1]!)).toThrow();
});
