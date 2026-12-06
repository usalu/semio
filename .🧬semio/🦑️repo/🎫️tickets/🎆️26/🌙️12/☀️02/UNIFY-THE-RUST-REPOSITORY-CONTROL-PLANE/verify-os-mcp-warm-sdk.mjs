/** 🧪️ Observe warm public OS MCP handoff and reconnect through the official SDK. */

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const [binary, root, backend] = process.argv.slice(2);
const fixturePath = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧪️tests/🔣️.json");
const corpus = JSON.parse(await readFile(fixturePath,"utf8"));
const expected = corpus.replies.find(row => row.name === "initialize-echoes-the-requested-version").reply.result;
let roster;
for (const language of ["en","de"]) {
 const environment = {...process.env,SEMIO_LANGUAGE:language,SEMIO_OS_MCP_BIN:backend};
 for (const name of ["SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_AGENT_SESSION","SEMIO_BUILD_MODE","SEMIO_PLUGIN_CATALOG"]) delete environment[name];
 const client = new Client({name:"os-mcp-warm-sdk",version:"1"});
 const transport = new StdioClientTransport({command:binary,args:["dev","mcp","stdio","os"],cwd:root,env:environment,stderr:"pipe"});
 const diagnostics=[];
 transport.stderr?.on("data",data=>{if(diagnostics.length<20)diagnostics.push(String(data).slice(0,2000));});
 const errors=[];
 client.onerror = error => errors.push(error.message);
 try {
  const started=performance.now();
  await client.connect(transport);
  const initMilliseconds=performance.now()-started;
  assert.deepEqual(client.getServerVersion(),expected.serverInfo);
  assert.deepEqual(client.getServerCapabilities(),expected.capabilities);
  assert.equal(client.getInstructions(),expected.instructions);
  await client.ping();
  const response=await client.listTools(undefined,{timeout:15000});
  const names=response.tools.map(tool=>tool.name).sort();
  assert(names.length>0,diagnostics.join(""));
  if(roster===undefined) roster=names;
  else assert.deepEqual(names,roster);
  assert.deepEqual(errors,[]);
  console.log(JSON.stringify({language,signature:client.getServerVersion(),tools:names.length,initMilliseconds}));
 } finally { await client.close(); }
}
