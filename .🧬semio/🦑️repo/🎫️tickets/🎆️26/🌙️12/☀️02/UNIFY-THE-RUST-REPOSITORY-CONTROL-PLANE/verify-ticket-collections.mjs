/** 🧪️ Compares native ticket and goal reads through the MCP SDK and GraphQL CLI. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { parse as parseYaml } from "yaml";

const [mode, root, ...binaries] = process.argv.slice(2);
const generated = join(import.meta.dirname, "🗑️generated");
const environment = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_RUN_DIRECTORY: generated };
delete environment.REPO_ROOT;
delete environment.SEMIO_WORKSPACE_ROOT;
const opts = { timeout: 30000 };

function write(file, value) {
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify(value));
}

async function connected(binary, cwd, run) {
    const client = new Client({ name: "repo-ticket-collection-proof", version: "1" });
    try {
        await client.connect(new StdioClientTransport({ command: resolve(binary), args: ["mcp", "--repo", cwd], cwd, env: environment }));
        await run(client);
    } finally { await client.close(); }
}

function graphql(binary, cwd, query) {
    const response = spawnSync(resolve(binary), ["graphql", "--json", query], { cwd, env: environment, encoding: "utf8", timeout: 30000 });
    assert.equal(response.status, 0, String(response.stderr || response.error));
    return JSON.parse(response.stdout);
}

const checkpoint = "repo://tickets";
const pageToken = /\nNext page: call ticket_page with cursor ([a-f0-9]{64}:[0-9]+)$/;
const data = async (client, uri) => (await client.readResource({ uri }, opts)).contents[0].text;
const continuation = async (client, cursor) => client.callTool({ name: "ticket_page", arguments: { cursor } }, undefined, opts);

if (mode === "measure") {
    const median = samples => [...samples].sort((a, b) => a - b)[Math.floor(samples.length / 2)].toFixed(1);
    for (const binary of binaries) {
        const times = Object.fromEntries(["goals", "tickets", "root", "ticket-continuation", "graphql-ticket", "graphql-filter"].map(name => [name, []]));
        const measured = async (name, work) => {
            const start = performance.now();
            const value = await work();
            times[name].push(performance.now() - start);
            return value;
        };
        await connected(binary, root, async (client) => {
            for (let i = 0; i < 5; i++) {
                await measured("goals", () => data(client, "repo://goals"));
                const first = await measured("tickets", () => data(client, checkpoint));
                const token = pageToken.exec(first)?.[1];
                assert.ok(token);
                await measured("ticket-continuation", async () => assert.ok(!(await continuation(client, token)).isError));
                await measured("root", () => data(client, "repo://"));
            }
        });
        const slug = "UNIFY-THE-RUST-REPOSITORY-CONTROL-PLANE";
        for (let i = 0; i < 5; i++) {
            await measured("graphql-ticket", () => assert.equal(graphql(binary, root, `{ ticket(slug:"${slug}") { slug } }`).ticket.slug, slug));
            await measured("graphql-filter", () => assert.ok(graphql(binary, root, `{ tickets(filter:{filter:"${slug}", matchCase:true}) { slug } }`).tickets.some(row => row.slug === slug)));
        }
        console.log(binary, Object.fromEntries(Object.entries(times).map(([name, durations]) => [name, median(durations)])));
    }
} else {
    const scratch = mkdtempSync(join(generated, "pg-"));
    const workspace = join(scratch, "r");
    const tickets = join(workspace, ".🧬semio", "🦑️repo", "🎫️tickets");
    const doc = (day, slug) => join(tickets, "🎆️26", "🌙️12", `☀️${day}`, slug, "🎫️ticket.json");
    const longPrompt = "ä 👩🏽‍💻 a data: row\n".repeat(1450);
    const interaction = { kind: "ticket.open", date: "2026-12-01 09:00:00", author: "Example <example@test>", system: "cli",
        client: "codex", checkpoint: "abc", prompt: longPrompt, files: [{ path: "☕/é.css" }] };
    const first = { title: "First", status: "open", goal: "SELF", interactions: [interaction] };
    const later = { title: "Later", status: "closed", description: "last body" };
    const other = { title: "Other", status: "open" };
    const goalDoc = join(workspace, ".🧬semio/🦑️repo/🎯️goals/SELF/🎯️goal.json");
    const goal = { title: "Goal", description: "", prompt: "goal", status: "open", client: "codex", llm: "gpt-6.2-sol" };
    let expected;
    try {
        write(join(workspace, "package.json"), { workspaces: [] });
        write(join(workspace, "📋️project.json"), {});
        write(goalDoc, goal);
        write(doc("01", "A"), first);
        write(doc("01", "B"), other);
        write(doc("02", "A"), later);
        for (const binary of binaries) {
            const query = graphql(binary, workspace, `{ earliest: ticket(slug:"A") { title files { path }
                interactions { prompt } by: interactions { author } }
                later: ticket(year:26,month:12,day:2,slug:"A") { title }
                filtered: tickets(filter:{filter:"A", matchCase:true, matchWholeWord:true}) { slug status } }`);
            assert.equal(query.earliest.title, "First");
            assert.equal(query.earliest.interactions[0].prompt, longPrompt);
            assert.equal(query.earliest.by[0].author, interaction.author);
            assert.equal(query.earliest.files[0].path, "☕/é.css");
            assert.equal(query.later.title, "Later");
            assert.deepEqual(query.filtered, [{ slug: "A", status: "OPEN" }, { slug: "A", status: "CLOSED" }]);
            await connected(binary, workspace, async (client) => {
                const goals = await data(client, "repo://goals");
                assert.equal(parseYaml(goals)[0].title, "Goal");
                write(goalDoc, { ...goal, title: "New goal title" });
                assert.equal(parseYaml(await data(client, "repo://goals"))[0].title, "New goal title");
                write(goalDoc, goal);
                const firstPage = await data(client, checkpoint);
                const match = pageToken.exec(firstPage);
                assert.ok(match);
                let text = firstPage.slice(0, match.index);
                let page = match[1];
                while (page) {
                    const result = await continuation(client, page);
                    assert.ok(!result.isError);
                    const payload = JSON.parse(result.content[0].text);
                    text += payload.text;
                    page = payload.nextCursor;
                    if (page) assert.equal(Number(page.split(":")[1]), Array.from(text).length);
                }
                const hash = createHash("sha256").update(text).digest("hex");
                assert.equal(hash, match[1].split(":")[0]);
                assert.deepEqual(parseYaml(text).repo.tickets.map(row => row.title), ["First", "Other", "Later"]);
                if (expected) assert.deepEqual({ text, goals, query, token: match[1] }, expected);
                else expected = { text, goals, query, token: match[1] };
                write(doc("02", "A"), { ...later, title: "Late change" });
                await assert.rejects(continuation(client, match[1]), /ticket listing changed/);
                const update = await data(client, checkpoint);
                assert.notEqual(pageToken.exec(update)[1], match[1]);
                write(doc("02", "A"), later);
            });
        }
        console.log("GraphQL selections, historical order, YAML bytes, SHA-256, stale cursor, and fresh goal read passed");
    } finally { rmSync(scratch, { recursive: true }); }
}
