import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const [binary, root, cut = root] = process.argv.slice(2);
const build=join(cut,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const read=path=>JSON.parse(readFileSync(join(build,path),"utf8"));
const contract=read("⌨️command/🧭️selection/🧬️schema/routes.json"), catalog=read("⚙️operations/🔣️catalog.json");
const cli=execFileSync(binary,["doctor","--build-routes"],{cwd:root,encoding:"utf8"});
const report=JSON.parse(cli);
assert(new Ajv().validate(contract,report));
assert.deepEqual(report.examples,read("⌨️command/🧭️selection/🔣️.json").cases);
assert.deepEqual(report.globalFlags,catalog.flags.filter(row=>!row.operations).map(row=>row.name));
assert.deepEqual(report.operations.map(({flags,subcommands,dryRun,progress,cancellable})=>({flags,subcommands,dryRun,progress,cancellable})),catalog.operations.map(row=>({flags:row.flags,subcommands:(row.subcommands??[]).map(sub=>({name:sub.name,flags:sub.flags??row.flags})),dryRun:row.dryRun,progress:row.progress,cancellable:row.cancellable})));
if (contract.properties.operations.items.required.includes('requires')) {
 assert.deepEqual(report.operations.map(r=>[r.requires,r.toolRequirements]),catalog.operations.map(r=>[r.requires,r.toolRequirements]));
}
assert.deepEqual(report.operations.map(r=>r.nativeHandlers),catalog.operations.map(r=>r.nativeHandlers??[]));
if (contract.properties.operations.items.required.includes('nativeGraphRequests')) {
 assert.deepEqual(report.operations.map(r=>r.nativeGraphRequests),catalog.operations.map(r=>r.nativeGraphRequests??[]));
}
assert.deepEqual(report.operations.map(r=>[r.operation,r.kernel]),catalog.operations.map(r=>[r.name,r.kernel]));
assert.equal(execFileSync(binary,["--lang=de","doctor","--json","--build-routes"],{cwd:root,encoding:"utf8"}),cli);
let session;
const client=new Client({name:"repo-build-routes",version:"1"});
try {
 await client.connect(new StdioClientTransport({command:binary,args:["mcp","codex","--repo",root],cwd:root,env:{...process.env}}));
 let cursor,doctor;
 do {const page=await client.listTools({cursor});doctor??=page.tools.find(tool=>tool.name==="doctor");cursor=page.nextCursor;} while(cursor);
 assert(doctor.inputSchema.properties.build_routes);
 const result=await client.callTool({name:"doctor",arguments:{build_routes:true,language:"de",agent:"build-routes-"+process.pid}});
 const body=result.structuredContent;
 session=body.agent?.session;
 assert.equal(body.ok,true,JSON.stringify(result.content).slice(-600));
 assert.deepEqual(body.data,report);
 console.log("MCP command",JSON.stringify(body.command));
 console.log("Public CLI, localized invocation, Ajv and official MCP agree on",report.operations.length,"routes.");
} finally {
 await client.close();
 if(session) execFileSync(binary,["session","close",session,"--json"],{cwd:root,stdio:"pipe"});
}
