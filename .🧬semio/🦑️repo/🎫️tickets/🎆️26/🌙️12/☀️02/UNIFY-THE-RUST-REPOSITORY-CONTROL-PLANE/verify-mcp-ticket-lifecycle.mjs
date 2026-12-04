/** 🎫 Exercise agent ticket writes and their persisted projection through the public SDK. */
import assert from "node:assert/strict";
import {existsSync, mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = mkdtempSync(join(ticket, "🗑️generated", "life-"));
const home = join(root, "home");
mkdirSync(home);
writeFileSync(join(root, "package.json"), '{"workspaces":[]}');
writeFileSync(join(root, "📋️project.json"), '{}');
const binary = resolve(process.argv[2]);
const env = {...process.env, HOME:home, USERPROFILE:home, XDG_DATA_HOME:home, SEMIO_LANGUAGE:"en",
    SEMIO_WORKSPACE_ROOT:root, REPO_ROOT:root, GIT_CEILING_DIRECTORIES:root, GIT_TRACE2_EVENT:join(home,"git-events.jsonl")};
const client = new Client({name:"lifecycle-check",version:"1"});
const transport = new StdioClientTransport({command:binary, args:["mcp","codex","--repo",root], cwd:root, env});

async function invoke(name, args) {
    const reply = await client.callTool({name, arguments:{...args,no_management:true}});
    assert(!reply.isError, JSON.stringify(reply.content));
    return JSON.parse(reply.content[0].text);
}

try {
    await client.connect(transport);
    const opened = await invoke("ticket_open",{emoji:"🎫️",title:"Lifecycle Proof",prompt:"Prüfen",goal:"CONTROL",no_issue:true});
    assert.match(opened.path,/^\d{2}\/\d{2}\/\d{2}\/LIFECYCLE-PROOF$/u);
    const [year, month, day, slug] = opened.path.split("/");
    const document = join(root,".🧬semio","🦑️repo","🎫️tickets","🎆️"+year,"🌙️"+month,"☀️"+day,slug,"🎫️ticket.json");
    function check(reply, status, kind) {
        const saved = JSON.parse(readFileSync(document,"utf8"));
        assert.equal(reply.path,opened.path);
        assert.equal(reply.ticket.status,status);
        assert.equal(saved.status,status);
        assert.equal(saved.title,reply.ticket.title);
        assert(saved.interactions.some(item=>item.kind===kind));
    }
    check(opened,"open","ticket.open");
    const calls = existsSync(env.GIT_TRACE2_EVENT) ? readFileSync(env.GIT_TRACE2_EVENT,"utf8").trim().split("\n").filter(Boolean).map(line=>JSON.parse(line)) : [];
    const checkpoints = calls.filter(row=>row.event==="start" && row.argv.slice(-2).join(" ")==="rev-parse HEAD");
    assert(checkpoints.length <= 1, `Ticket open made ${checkpoints.length} checkpoint probes`);

    check(await invoke("ticket_close",{path:opened.path,summary:"Checked",files:["one.txt"]}),"closed","ticket.close");
    check(await invoke("ticket_reopen",{path:opened.path,prompt:"Noch einmal"}),"open","ticket.reopen");
    console.log(JSON.stringify({lifecycle:["open","close","reopen"],persisted:true,checkpointProbes:checkpoints.length}));
} finally {
    await client.close();
    rmSync(root,{recursive:true,force:true});
}
