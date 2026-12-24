import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import fixture from "../../🧪️tests/🧫️fixtures/⛽️publication/🔣️.json";
import schema from "../../🧬️schema/⛽️publication/🔣️.json";
import { verifyEnergyOriginalSessionOracle } from "../../🧪️tests/🎟️source/🟦️.ts";
export function verifyEnergyPublicationOracle():void{
 verifyEnergyOriginalSessionOracle();
 assert.equal(new Ajv({strict:true}).compile(schema)(fixture),true);
 const publication=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");assert.equal(publication.includes(".finish()"),false);assert.equal(publication.includes(".encode()"),false);assert.equal(publication.includes("ESF1"),false);assert.equal(publication.includes(".clone()"),false);assert.equal(publication.includes("RetainedPayloadBuilder::admit_boxed"),true);assert.equal(publication.includes("wire.advance(source,port"),true);assert.equal(fixture.pageBytes,16384);assert.equal(fixture.maximumCopyBytes,4096);
}
