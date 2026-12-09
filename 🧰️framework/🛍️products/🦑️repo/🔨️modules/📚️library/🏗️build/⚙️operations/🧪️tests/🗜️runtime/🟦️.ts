import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {CATALOGUE_RUNTIME_FILE_V1,CATALOGUE_RUNTIME_SOURCE_V1,catalogueRuntimeTextV1} from "../../🗜️runtime/🟦️.ts";

test("the checked-in compact catalogue is exactly what the generator writes",()=>{
 expect(readFileSync(CATALOGUE_RUNTIME_FILE_V1,"utf8")).toBe(catalogueRuntimeTextV1());
});

test("the compact catalogue parses to the authored catalogue, every text of every language included",()=>{
 const authored=JSON.parse(readFileSync(CATALOGUE_RUNTIME_SOURCE_V1,"utf8"));
 expect(JSON.parse(readFileSync(CATALOGUE_RUNTIME_FILE_V1,"utf8"))).toEqual(authored);
 expect(authored.languages).toEqual(["en","de"]);
});
