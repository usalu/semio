import {cursorResults} from "./verify-mcp-cursor-wire.mjs";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {execFileSync} from "node:child_process";
import {CallToolResultSchema} from "@modelcontextprotocol/sdk/types.js";
import assert from "node:assert/strict";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const [binary, root] = process.argv.slice(2);
const catalogueRoot = process.env.SEMIO_PROOF_MCP_CATALOGUE_SOURCE ?? root;
if (catalogueRoot !== root) {
    const source = JSON.parse(readFileSync(join(catalogueRoot, ".snapshot.json"), "utf8"));
    const release = JSON.parse(readFileSync(join(dirname(binary), "release-source.json"), "utf8"));
    assert.equal(source.origin, root);
    assert.equal(source.digest, release.source);
}
const agent = "repo-sdk-" + process.pid;
let session;
const client = new Client({name:"repo-sdk-contract", version:"1"});
const transport = new StdioClientTransport({command:binary, args:["mcp","codex","--repo",root], cwd:root, env:{...process.env,SEMIO_LANGUAGE:"en"}});
try {
    const started=performance.now();
    await client.connect(transport);
    const initializedMs=performance.now()-started;
    async function readTools(){
        const tools=[], cursors=new Set(), pages=[];
        let cursor;
        do {
            assert(!cursors.has(cursor),"Repeated MCP pagination cursor");
            cursors.add(cursor);
            const before=performance.now();
            const page=await client.listTools({cursor});
            pages.push({items:page.tools.length,ms:performance.now()-before});
            tools.push(...page.tools);
            cursor=page.nextCursor;
        } while (cursor !== undefined);
        return {tools,pages};
    }
    const {tools,pages}=await readTools();
    if(process.argv[4]==="--timing"){
        const warm=[];
        for(let index=0;index<7;index++){
            const observation=await readTools();
            assert.deepEqual(observation.tools,tools);
            warm.push(observation.pages.map(page=>page.ms));
        }
        console.log(JSON.stringify({initializedMs,pages,warm}));
    }
    assert.equal(new Set(tools.map(t=>t.name)).size,tools.length);
    assert(tools.find(t=>t.name==="tools_list").execution.taskSupport==="optional");
    const listing = await client.readResource({uri:"repo://build-surface"});
    const build = JSON.parse(listing.contents[0].text);
    const owner=join(catalogueRoot,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp");
    const vectors=JSON.parse(readFileSync(join(owner,"🧪️tests/🧫️fixtures/🏗️build-surface.json"),"utf8"));
    for(const result of await cursorResults(client,root)){
        assert.equal(result.code,result.expected,JSON.stringify(result));
    }
    const policy=JSON.parse(readFileSync(join(owner,"🖼️assets/🏗️build-surface.json"),"utf8"));
    assert.deepEqual(build.tools.map(row=>row.tool).sort(),[...vectors.tools].sort());
    const advertised=new Map(tools.map(tool=>[tool.name,tool]));
    for(const row of build.tools){
        const tool=advertised.get(row.tool);
        assert(tool,"Missing MCP tool "+row.tool);
        assert.equal(tool.execution?.taskSupport,policy.kinds[row.kind].taskSupport,row.tool);
        assert.equal(tool.inputSchema.additionalProperties,false,row.tool);
    }
    const remotes=build.tools.filter(row=>row.remoteOperation);
    assert.deepEqual(remotes.map(row=>row.remoteOperation).sort(),Object.keys(policy.fleet.routes).sort());
    for(const row of remotes){
        assert.equal(row.operation,"fleet");
        assert.equal(row.subcommand,"run");
        assert.equal(advertised.get(row.tool).annotations.openWorldHint,true,row.tool);
    }
    const tasks = await client.experimental.tasks.listTasks();
    assert.equal(tasks.tasks.length,0);
    const stream=client.experimental.tasks.callToolStream({name:"tools_list",arguments:{agent,language:"en"}},undefined,{task:{ttl:10000},timeout:60000});
    const states=[];let taskId;
    for await(const message of stream){
        states.push(message.type);
        if(message.type==="taskCreated") taskId=message.task.taskId;
        if(message.type==="error"){
            if(taskId)console.error("task status",await client.experimental.tasks.getTask(taskId),"result",await client.experimental.tasks.getTaskResult(taskId,CallToolResultSchema).catch(e=>String(e)));
            throw message.error;
        }
        if(message.type==="result"){
            const body=message.result.structuredContent;
            assert.equal(body.ok,true);
            assert.deepEqual(body.command,["repo","tools","list","--json"]);
            session = body.agent.session;
        }
    }
    assert(states.includes("taskCreated"));
    assert(states.includes("result"));
    console.log("advertised tools",tools.length,"build tools",build.tools.length,"SDK events",states.join(","));
} finally {
    await client.close();
    if (session) execFileSync(binary, ["session","close",session,"--json"], {cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en"},stdio:"pipe"});
}
