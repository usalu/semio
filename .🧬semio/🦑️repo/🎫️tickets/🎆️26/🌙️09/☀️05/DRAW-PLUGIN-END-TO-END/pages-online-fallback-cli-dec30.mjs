/** 🧪️ Checks the real performance CLI refuses nonmatching releases before loading a browser. */
import assert from "node:assert/strict";
import { once } from "node:events";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { mkdtemp,readFile,rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url)),script=fileURLToPath(new URL("./pages-online-fallback-dec30.mjs",import.meta.url)),root=await mkdtemp(join(generated,"on-")),version="a".repeat(64);
let kind="preview",requests=0;
const server=createServer((request,response)=>{if(request.url!=="/semio-release.json")return response.writeHead(404).end();requests++;response.writeHead(200,{"Content-Type":"application/json"}).end(JSON.stringify({schema:"semio.release/v1",kind,version,entry:"assets/entry.js"}));});
try {
 server.listen(0,"127.0.0.1");await once(server,"listening");const origin=`http://127.0.0.1:${server.address().port}/`;
 const run=async(name,pin)=>{const output=join(root,name),child=spawn("repo",["tools","exec","--light","node","--",script,"--serve",origin,"--locale","en","--release-version",pin,"--output",output],{stdio:"ignore"});assert.equal((await once(child,"close"))[0],1);const report=JSON.parse(await readFile(join(output,"online-fallback.json"),"utf8"));assert.equal(report.failure.phase,"preflight");assert.equal(report.browserVersion,undefined);assert.equal(report.status,"failed");return report.failure.message;};
 assert.match(await run("preview",version),/production release/);kind="release";assert.match(await run("wrong","b".repeat(64)),/version changed/);assert.match(await run("missing-core",version),/Release files required/);assert.equal(requests,3);
 console.log("Online fallback CLI rejects preview, wrong version and missing core before browser launch.");
} finally {server.close();await rm(root,{recursive:true,force:true});}
