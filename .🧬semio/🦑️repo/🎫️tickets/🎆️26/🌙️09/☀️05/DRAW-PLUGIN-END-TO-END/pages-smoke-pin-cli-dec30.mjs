/** 🧪️ Exercises the actual Pages smoke CLI refusal paths without launching a browser. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { once } from "node:events";
import { createServer } from "node:http";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
const script=fileURLToPath(new URL("./pages-smoke-dec28.mjs",import.meta.url)),version="a".repeat(64);
let kind="preview",requests=0;
const server=createServer((request,response)=>{if(request.url!=="/semio-release.json")return response.writeHead(404).end();requests++;response.writeHead(200,{"Content-Type":"application/json"}).end(JSON.stringify({schema:"semio.release/v1",kind,version,entry:"assets/entry.js"}));});
try {
 server.listen(0,"127.0.0.1");await once(server,"listening");
 const origin=`http://127.0.0.1:${server.address().port}/`;
 const missing=spawn("repo",["tools","exec","--light","node","--",script,origin,"en","webkit","--release-version",version],{stdio:["ignore","pipe","pipe"]});
 let failure="";missing.stderr.setEncoding("utf8");missing.stderr.on("data",x=>failure+=x);
 assert.equal((await once(missing,"close"))[0],1);assert.match(failure,/requires --manifest-sha256/);assert.equal(requests,0);
 const run=async pin=>{const body=JSON.stringify({schema:"semio.release/v1",kind,version,entry:"assets/entry.js"}),digest=createHash("sha256").update(body).digest("hex");const child=spawn("repo",["tools","exec","--light","node","--",script,origin,"en","webkit","--release-version",pin,"--manifest-sha256",digest],{stdio:["ignore","pipe","pipe"]});let text="";child.stdout.setEncoding("utf8");child.stderr.setEncoding("utf8");child.stdout.on("data",x=>text+=x);child.stderr.on("data",x=>text+=x);assert.equal((await once(child,"close"))[0],1);assert.match(text,/\[preflight\].*semio-release\.json/);assert.doesNotMatch(text,/browserType\.launch/);return text;};
 assert.match(await run(version),/production release/);kind="release";assert.match(await run("b".repeat(64)),/version changed/);assert.equal(requests,2);
 console.log("Pages smoke rejected preview and wrong version before browser launch.");
} finally {server.close();}
