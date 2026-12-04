import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const [binary, root] = process.argv.slice(2);
const owner = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📝️todos";
const folder = owner + "/🧪️tests/🔍️todo-scanning/";
const files = [folder+"🐹️.go", folder+"🥒️.feature", folder+"🦀️.rs"];
const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const ordinary="🧰️framework/🔨️modules/🧬️schema/✅️validator/🧪️tests/📇️tuple/🟦️.ts";
const preflight=build+"/🩺️preflight/🧪️tests/🟦️.ts";
const cases=[
 {language:"de",files,expected:[["case",folder+"🥒️.feature"]]},
 {language:"en",files:[preflight,ordinary,preflight],expected:[["suite",preflight],["plain",ordinary]]},
];
const client = new Client({name:"case-plan-verifier",version:"1"});
const sessions=new Set();
try {
    await client.connect(new StdioClientTransport({command:binary,args:["mcp","codex","--repo",root],cwd:root,env:{...process.env}}));
    for(const entry of cases){
        const cli=JSON.parse(execFileSync(binary,["--repo",root,"test-file","--lang="+entry.language,"--dry-run","--json",...entry.files],{cwd:root,encoding:"utf8"}));
        assert.deepEqual(cli.files.map(row=>[row.mode,row.file]),entry.expected);
        const stream=client.experimental.tasks.callToolStream({name:"test_file",arguments:{files:entry.files,dry_run:true,language:entry.language,agent:"case-plan-"+process.pid}},undefined,{task:{ttl:60000},timeout:60000});
        let created=false,delivered=false;
        for await(const message of stream){
            if(message.type==="taskCreated")created=true;
            if(message.type==="error")throw message.error;
            if(message.type==="result"){
                const body=message.result.structuredContent;
                if(body.agent?.session)sessions.add(body.agent.session);
                assert.equal(body.ok,true,JSON.stringify(body));
                assert.deepEqual(body.data,cli);
                delivered=true;
            }
        }
        assert(created && delivered);
        console.log(entry.language,cli.files.map(row=>row.mode).join(","),"CLI and asynchronous MCP agree");
    }
} finally {
    await client.close();
    for(const session of sessions)execFileSync(binary,["--repo",root,"session","close",session,"--json"],{cwd:root,stdio:"pipe"});
}
