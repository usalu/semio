import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {classifyRequest} from "./privacy-classifier.mjs";
const fixture=JSON.parse(readFileSync(new URL("./privacy-cases.json",import.meta.url),"utf8"));
test("neutral destination and method classes never return URL or query",()=>{
  for(const row of fixture.cases){
    const value=classifyRequest(fixture.origin,row.url,row.method,row.channel);
    assert.deepEqual(value,row.expected);
    assert.deepEqual(Object.keys(value).sort(),["action","destination"]);
    assert.ok(!JSON.stringify(value).includes("secret"));
  }
});
test("site origin must be exact trusted IPv4 loopback",()=>{
  for(const origin of ["https://privacy.invalid/","http://127.0.0.1:8123/path","http://localhost:8123/","http://127.0.0.1:8123/?secret=1"])
    assert.throws(()=>classifyRequest(origin,"http://127.0.0.1:8123/","GET"),/loopback/);
});
