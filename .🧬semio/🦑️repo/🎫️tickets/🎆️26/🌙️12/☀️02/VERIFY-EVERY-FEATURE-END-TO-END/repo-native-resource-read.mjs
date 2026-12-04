import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createInterface} from "node:readline";
import {Readable} from "node:stream";
import {fileURLToPath} from "node:url";
import {Database} from "bun:sqlite";
const root=fileURLToPath(new URL("../../../../../../../",import.meta.url));
const binary=fileURLToPath(new URL("./🗑️generated/repo-owner-smoke.go.exe",import.meta.url));
const file=Bun.file(binary),bytes=new Uint8Array(await file.arrayBuffer());
const binarySha=createHash("sha256").update(bytes).digest("hex");
const child=Bun.spawn([binary,"--repo",root,"mcp"],{cwd:root,stdin:"pipe",stdout:"pipe",stderr:"pipe"});
const errors=new Response(child.stderr).text(),lines=createInterface({input:Readable.fromWeb(child.stdout)})[Symbol.asyncIterator]();
const deadline=setTimeout(()=>child.kill(),120000),results=[];
let id=0;
function send(value){child.stdin.write(JSON.stringify({jsonrpc:"2.0",...value})+"\n");child.stdin.flush();}
async function request(method,params){
 const requestId=++id;send({id:requestId,method,params});
 const next=await lines.next();assert.equal(next.done,false,"native process closed while reading "+method);
 const reply=JSON.parse(next.value);assert.equal(reply.jsonrpc,"2.0");assert.equal(reply.id,requestId);assert.equal(reply.error,undefined);
 return reply.result;
}
try{
 const init=await request("initialize",{protocolVersion:"2025-11-25",capabilities:{},clientInfo:{name:"resource-read-proof",version:"1"}});
 assert.equal(init.protocolVersion,"2025-11-25");send({method:"notifications/initialized"});
 const expectedUris=process.argv.includes("--goals-only")?["repo://goals"]:["repo://goals","repo://tickets"];
 for(const uri of expectedUris){
  console.log("Reading "+uri);
  const result=await request("resources/read",{uri});
  assert.ok(Array.isArray(result.contents)&&result.contents.length);
  assert.ok(result.contents.every(row=>row.uri===uri&&typeof row.text==="string"&&row.text.length>0));
  const content=result.contents.map(row=>row.text).join("\n");
  results.push({uri,entries:result.contents.length,characters:content.length,sha256:createHash("sha256").update(content).digest("hex")});
 }
 child.stdin.end();assert.equal(await child.exited,0,await errors);
 using db=new Database(":memory:");
 const rows=db.query("select json_extract(value,'$.uri') uri, json_extract(value,'$.characters') characters from json_each(?1) order by key").all(JSON.stringify(results));
 assert.deepEqual(rows.map(row=>row.uri),expectedUris);
 assert.ok(rows.every(row=>row.characters>0));
 const report={binary,binaryBytes:bytes.length,binarySha,protocol:init.protocolVersion,resources:results};
 await Bun.write(new URL("./🗑️generated/repo-native-resource-read-evidence.json",import.meta.url),JSON.stringify(report,null,2));
 console.log(JSON.stringify(report));
}finally{clearTimeout(deadline);if(child.exitCode===null)child.kill();await child.exited;}
