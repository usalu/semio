import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./firefox-bidi-vectors.json";
import schema from "./firefox-bidi-vectors.schema.json";
import {parseBidiEndpointV1,firefoxProfilePreferencesV1} from "./firefox-bidi.ts";
test("Firefox BiDi listeners are confined to the announced loopback endpoint",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 using db=new Database(":memory:");
 const oracle=db.query("select case when ?1 is not null and ?1 between 1 and 65535 then 'ws://127.0.0.1:'||?1||'/session' else null end expected");
 for(const row of fixture.cases){
  const found=/^WebDriver BiDi listening on ws:\/\/127\.0\.0\.1:(\d+)$/m.exec(row.log);
  const expected=(oracle.get(found?Number(found[1]):null) as {expected:string|null}).expected;
  expect(row.expected).toBe(expected);expect(parseBidiEndpointV1(row.log)).toBe(expected);
 }
});

test("isolated profile requests the acceptance locale",()=>{const rows=Array.from(firefoxProfilePreferencesV1().matchAll(/user_pref\(("[^"]+"),\s*("[^"]+")\);/g),match=>[JSON.parse(match[1]!),JSON.parse(match[2]!)]);expect(Object.fromEntries(rows)).toEqual({"intl.accept_languages":"en-US,en","intl.locale.requested":"en-US"})});
