/** 🧪️ Uses the official MCP SDK and an independent schema validator to compare dated ticket pages. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

const [mode, checkout, ...binaries] = process.argv.slice(2);
const mcp = join(checkout, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp");
const schema = JSON.parse(readFileSync(join(mcp, "🧬️schema/🎫️ticket-page.json"), "utf8"));
const fixture = JSON.parse(readFileSync(join(mcp, "🧪️tests/🧫️fixtures/🎫️ticket-page.json"), "utf8"));
const validate = new Ajv2020({ strict: false }).compile(schema);
const generated = join(import.meta.dirname, "🗑️generated");
const base = "repo://tickets/page";
const timeout = 30000;
const args = (values) => values.filter(Boolean).join("&");
const uri = (query) => query ? base + "?" + query : base;

function document(root, path, value) {
    const file = join(root, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, JSON.stringify(value));
    assert.ok(file.length <= 256, file);
    return file;
}

function ticketFile(root, key, value) {
    const [year, month, day, ...slug] = key.split("/");
    return document(root, [".🧬semio/🦑️repo/🎫️tickets", "🎆️"+year, "🌙️"+month, "☀️"+day, ...slug, "🎫️ticket.json"].join("/"), value);
}

function spelling(root) {
    return realpathSync(root).replaceAll("\\", "/").replace(/^\/\/\?\/UNC\//, "//").replace(/^\/\/\?\//, "");
}

const wires = new WeakMap();

class ObservedStdio extends StdioClientTransport {
    constructor(options) { super(options); this.progress = []; }
    async start() {
        const receive = this.onmessage;
        this.onmessage = message => {
            if (message.method === "notifications/progress") {
                this.progress.push(message.params.progress);
                this.onProgress?.();
            }
            receive?.(message);
        };
        return super.start();
    }
}

async function connected(binary, root, run) {
    const client = new Client({ name: "dated-ticket-page-proof", version: "1" });
    const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_RUN_DIRECTORY: generated };
    delete env.SEMIO_WORKSPACE_ROOT;
    delete env.REPO_ROOT;
    try {
        const wire = new ObservedStdio({ command: resolve(binary), args: ["mcp", "--repo", root], cwd: root, env });
        wires.set(client,wire);
        await client.connect(wire);
        await run(client);
    } finally { await client.close(); }
}

async function read(client, query, options = {}) {
    const resource = (await client.readResource({ uri: uri(query) }, { timeout, ...options })).contents[0];
    assert.equal(resource.mimeType, "application/json");
    assert.equal(resource.uri, uri(query));
    assert.ok(Buffer.byteLength(resource.text) <= schema.definitions.Protocol.const.maximumBytes);
    const page = JSON.parse(resource.text);
    assert.ok(validate(page), JSON.stringify(validate.errors));
    return page;
}

async function chain(client, root, query, limit) {
    const pages = [];
    let cursor = "";
    do {
        const wire = wires.get(client);
        const first = wire.progress.length;
        const page = await read(client, args([query, "limit="+limit, cursor && "cursor="+cursor]), { onprogress: () => undefined });
        const reports = wire.progress.slice(first);
        assert.ok(page.items.length <= limit);
        assert.equal(reports[0], 0);
        assert.ok(reports.at(-1) > 0, JSON.stringify({query,reports}));
        pages.push(page);
        const previous = cursor;
        cursor = page.nextCursor ?? "";
        if (cursor) {
            assert.notEqual(cursor, previous);
            const scope = createHash("sha256").update(spelling(root)+"\0tickets\0"+page.date).digest("hex");
            const key = Buffer.from(page.items.at(-1).path).toString("hex");
            assert.equal(cursor, "v1."+scope+"."+key);
        }
        assert.ok(pages.length <= 50);
    } while (cursor);
    return pages;
}

if (mode === "measure") {
    const median = values => [...values].sort((a,b) => a-b)[Math.floor(values.length/2)].toFixed(1);
    for (const binary of binaries) {
        await connected(binary, checkout, async client => {
            for (const scope of ["year=2026&month=12","year=2026"]) {
                const times = [], checks = [];
                for (let i=0;i<5;i++) {
                    const start = performance.now();
                    const page = await read(client, scope+"&limit=64");
                    times.push(performance.now()-start);
                    if (i===0) console.log(binary,scope,page.items.length,Buffer.byteLength(JSON.stringify(page)));
                    if (page.nextCursor) {
                        const next = performance.now();
                        const continuation = await read(client,scope+"&limit=64&cursor="+page.nextCursor);
                        checks.push(performance.now()-next);
                        assert.ok(continuation.items.length > 0);
                    }
                }
                console.log(binary,scope,"median ms",median(times),...(checks.length ? ["continuation",median(checks)] : []));
            }
        });
    }
} else {
    const scratch = mkdtempSync(join(generated,"dp-"));
    const root = join(scratch,"r");
    const other = join(scratch,"s");
    try {
        for (const work of [root,other]) {
            document(work,"package.json",{ workspaces:[] });
            document(work,"📋️project.json",{});
        }
        for (const record of fixture.tickets) ticketFile(root,record.path,record.invalid ? { title:"Invalid" } : record);
        if (process.platform !== "win32") {
            const foreign = ticketFile(other,"26/12/01/OUTSIDE",{title:"Outside",status:"open"});
            const regular = fixture.tickets.find(row => row.path.endsWith("A-B")).path;
            const local = ticketFile(root,regular,fixture.tickets.find(row => row.path === regular));
            symlinkSync(dirname(foreign),join(dirname(dirname(local)),"ALIAS"),"dir");
        }
        const reference = [];
        for (const binary of binaries) {
            await connected(binary,root,async client => {
                const templates = (await client.listResourceTemplates()).resourceTemplates;
                assert.deepEqual(templates.find(value => value.name === "tickets-page")?.uriTemplate,schema.definitions.Protocol.const.template);
                for (const [index,vector] of fixture.pages.entries()) {
                    const pages = await chain(client,root,vector.query,2);
                    assert.ok(pages.every(page => page.date === vector.date));
                    const rows = pages.flatMap(page => page.items);
                    assert.deepEqual(rows.map(row => row.path.normalize("NFC")),vector.paths);
                    for (const row of rows) {
                        const expected = fixture.tickets.find(record => record.path === row.path.normalize("NFC"));
                        assert.deepEqual([row.title,row.status,row.goal],[expected.title,expected.status,expected.goal??""]);
                    }
                    if (reference[index]) assert.deepEqual(pages,reference[index]);
                    else reference[index] = pages;
                }
                for (const row of fixture.invalid) await assert.rejects(read(client,row.query),error=>error.code===-32602 && error.message.includes(row.message));
                const canonical = "year=2026&month=12&day=1&limit=1";
                const first = await read(client,canonical);
                const token = first.nextCursor;
                assert.ok(token);
                await assert.rejects(read(client,"year=2025&cursor="+token),{code:-32602});
                await connected(binary,other,async client => {
                    await assert.rejects(read(client,canonical+"&cursor="+token),{code:-32602});
                });
                const old = fixture.tickets.find(row => row.path.endsWith("A/CHILD"));
                const tombstone = ticketFile(root,old.path,old);
                rmSync(tombstone);
                const behind = ticketFile(root,"26/12/01/A/AAAA",{title:"Before",status:"open"});
                const ahead = ticketFile(root,"26/12/01/A/ZETA",{title:"After",status:"open"});
                const next = await read(client,canonical.replace("2026","26")+"&cursor="+token);
                assert.equal(next.items[0].path,"26/12/01/A/ZETA");
                assert.equal((await read(client,canonical)).items[0].path,"26/12/01/A/AAAA");
                rmSync(behind);
                rmSync(ahead);
                ticketFile(root,old.path,old);
                const stop = new AbortController();
                const wire = wires.get(client);
                wire.onProgress = () => stop.abort(new Error("cancel page proof"));
                try { await assert.rejects(read(client,canonical,{signal:stop.signal,onprogress:()=>undefined}),/cancel page proof/); }
                finally { wire.onProgress = undefined; }
                assert.equal((await read(client,canonical)).items[0].path,old.path);
                const big = [];
                for (let index=0;index<10;index++) big.push(ticketFile(root,`26/12/03/LARGE-${index}`,{title:"x".repeat(9000),status:"closed"}));
                const clipped = await chain(client,root,"year=2026&month=12&day=3",20);
                assert.ok(clipped.length > 1);
                assert.equal(clipped.flatMap(page=>page.items).length,10);
                for (const path of big) rmSync(path);
            });
        }
        console.log("Dated ticket page discovery, dates, schema, cursor parity, live continuation, symlink scope, byte budget, progress and cancellation passed");
    } finally { rmSync(scratch,{recursive:true}); }
}
