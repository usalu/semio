import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheRefusalKeyV1,createCacheRefusalHoldsV1} from "../../🚧️refusal/🟦️.ts";
import fixture from "./🔣️.json";

const root=mkdtempSync(join(tmpdir(),"semio-hold-keys-"));
afterAll(()=>{rmSync(root,{recursive:true,force:true});});

test("the vectors are the output of the independent Python oracle",()=>{
 const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"--check"],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
});

test("a hold key names the kind of the request and its server",()=>{
 for(const ask of fixture.asks)expect(cacheRefusalKeyV1(ask.method,ask.url)).toBe(ask.key);
});

test("a credential one server refused holds no request to another server",()=>{
 const holds=createCacheRefusalHoldsV1({root,policy:{holdBaseMilliseconds:5000,holdMaximumMilliseconds:60000,holdFactor:2,observeMilliseconds:0}});
 const [cache,,write,scheduler]=fixture.asks;
 holds.refuse(cacheRefusalKeyV1(cache!.method,cache!.url),holds.stamp(),"unknown");
 expect(holds.held(cacheRefusalKeyV1(cache!.method,cache!.url))).toBeDefined();
 expect(holds.held(cacheRefusalKeyV1(write!.method,write!.url))).toBeUndefined();
 expect(holds.held(cacheRefusalKeyV1(scheduler!.method,scheduler!.url))).toBeUndefined();
});
