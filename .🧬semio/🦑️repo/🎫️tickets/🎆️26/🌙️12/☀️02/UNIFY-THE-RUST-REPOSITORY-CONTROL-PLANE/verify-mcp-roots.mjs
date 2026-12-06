/** 🧪️ Uses an official SDK client to verify real stdio workspace negotiation. */
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, parse, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { ListRootsRequestSchema } from "@modelcontextprotocol/sdk/types.js";
import { parse as parseYaml } from "yaml";

const binary = resolve(process.argv[2]);
const prefix = process.argv.slice(3);
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const scratch = mkdtempSync(join(generated, "roots-"));
const outside = parse(scratch).root;
const env = { ...process.env, SEMIO_LANGUAGE: "en" };
delete env.SEMIO_WORKSPACE_ROOT;
delete env.REPO_ROOT;

function document(root, rel, record) {
    const file = join(root, rel);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify(record), "utf8");
}

function seed(directory, label, paired = true) {
    const root = join(scratch, directory);
    if (paired) {
        document(root, "package.json", { workspaces: [] });
        document(root, "📋️project.json", {});
    }
    document(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️02/OPEN/🎫️ticket.json", { title: label + " ticket", status: "open" });
    document(root, ".🧬semio/🦑️repo/🎯️goals/GOAL/🎯️goal.json", { title: label + " goal", description: "", prompt: "", status: "open", client: "codex", llm: "gpt-6.2-sol" });
    mkdirSync(join(root, "child"), { recursive: true });
    return root;
}

const uri = (root) => ({ uri: pathToFileURL(root).href });
const one = seed("one space", "First");
const two = seed("two", "Second");
const explicit = seed("unpaired", "Explicit", false);
if(process.env.SEMIO_PROOF_ROOT_FILES==="1")writeFileSync(join(one,"selected.rs"),"pub fn selected() {}\n");

async function connected({ roots, cwd = outside, arguments_ = [], environment = {} }, test) {
    let advertised = roots;
    let queries = 0;
    const client = new Client({ name: "repo-roots-proof", version: "1" },
        { capabilities: roots === undefined ? {} : { roots: { listChanged: true } } });
    if (roots !== undefined) client.setRequestHandler(ListRootsRequestSchema, async () => {
        queries += 1;
        const answer = advertised;
        await delay(50);
        return { roots: answer };
    });
    const transport = new StdioClientTransport({ command: binary, args: [...prefix, "mcp", "codex", ...arguments_], cwd, env: { ...env, ...environment } });
    try {
        await client.connect(transport);
        await test(client, () => queries, async (updated) => {
            advertised = updated;
            await client.sendRootsListChanged();
        });
    } finally {
        await client.close();
    }
}

async function collection(client, name) {
    const result = await client.readResource({ uri: "repo://" + name });
    assert.equal(result.contents.length, 1);
    const body = parseYaml(result.contents[0].text);
    return Array.isArray(body) ? body : body.repo[name];
}

try {
    await connected({ roots: [uri(one), uri(one), uri(explicit)] }, async (client, count, update) => {
        const observed = await collection(client, "tickets");
        console.log(JSON.stringify({prefix,phase:"first-root",queries:count(),titles:Array.isArray(observed)?observed.map((row)=>row.title):null}));
        if(process.env.SEMIO_PROOF_ROOT_FILES==="1"){const response=await client.readResource({uri:"repo://files"});console.log(JSON.stringify({phase:"files",data:JSON.parse(response.contents[0].text)}));}
        assert.deepEqual(Array.isArray(observed)?observed.map((row)=>row.title):observed, ["First ticket"]);
        assert.deepEqual((await collection(client, "goals")).map((row) => row.title), ["First goal"]);
        assert.equal(count(), 1);
        await update([uri(two)]);
        await assert.rejects(() => collection(client, "tickets"), /root changed/i);
        await update([uri(one)]);
        assert.deepEqual((await collection(client, "tickets")).map((row) => row.title), ["First ticket"]);
        assert.equal(count(), 3);
    });
    await connected({ roots: [uri(one), uri(two)] }, async (client) => {
        await assert.rejects(() => collection(client, "tickets"), /multiple repositories/i);
    });
    await connected({ roots: [uri(join(one, "child"))] }, async (client) => {
        await assert.rejects(() => collection(client, "goals"), /no accessible repository/i);
    });
    await connected({}, async (client) => {
        assert((await client.listTools()).tools.length > 0);
        await assert.rejects(() => collection(client, "tickets"), /did not advertise roots/i);
    });
    await connected({ roots: [uri(two)], arguments_: ["--repo", explicit] }, async (client, count) => {
        assert.deepEqual((await collection(client, "tickets")).map((row) => row.title), ["Explicit ticket"]);
        assert.equal(count(), 0);
    });
    await connected({ roots: [uri(two)], cwd: join(one, "child") }, async (client, count) => {
        assert.deepEqual((await collection(client, "tickets")).map((row) => row.title), ["First ticket"]);
        assert.equal(count(), 0);
    });
    await connected({ roots: [uri(two)], environment: { SEMIO_WORKSPACE_ROOT: one } }, async (client, count) => {
        assert.deepEqual((await collection(client, "goals")).map((row) => row.title), ["First goal"]);
        assert.equal(count(), 0);
    });
    console.log(JSON.stringify({ prefix, result: "passed" }));
    console.log("The official MCP SDK bound tickets and goals from an unrelated directory, enforced scope and refresh, and preserved explicit/env/local priority.");
} finally {
    rmSync(scratch, { recursive: true, force: true });
}
