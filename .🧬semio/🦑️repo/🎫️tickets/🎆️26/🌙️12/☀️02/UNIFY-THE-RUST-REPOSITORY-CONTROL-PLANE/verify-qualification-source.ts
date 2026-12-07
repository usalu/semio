import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./qualification-source-cases.json";
import { pruneCheckoutSnapshotsV1, withCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const schema = {
    type: "object", required: ["schema", "contents", "cases"], additionalProperties: false,
    properties: {
        schema: { const: "semio.qualification-source-lifetime/v1" }, contents: { type: "string" },
        cases: {
            type: "array", minItems: 3, items: {
                type: "object", required: ["mode", "exit", "during", "after"], additionalProperties: false,
                properties: {
                    mode: { enum: ["held", "unheld"] }, exit: { type: "integer" },
                    during: { enum: [0, 1] }, after: { enum: [0, 1] },
                },
            },
        },
    },
};
if (!new Ajv().validate(schema, fixture)) throw Error("Invalid portable qualification Source fixture");
const generated = join(import.meta.dir, "🗑️generated");
const base = realpathSync(mkdtempSync(join(generated, "qs-")));
const holder = join(import.meta.dir, "with-qualification-source.ts");
const oracle = new Database(":memory:");
oracle.run("create table custody (id text primary key)");
const removable = () => (oracle.query("select count(*)=0 as count from custody").get() as { count: number }).count;
const probe = `
const fs = require("node:fs");
const [file, ready, release, wanted, code] = process.argv.slice(1);
fs.writeFileSync(ready, "");
const heartbeat = setInterval(() => {
    if (!fs.existsSync(release)) return;
    clearInterval(heartbeat);
    if (!fs.existsSync(file)) process.exit(17);
    process.exit(fs.readFileSync(file, "utf8") === wanted ? Number(code) : 18);
}, 10);
`;
const launch = (args: string[]) => {
    const child = spawn("repo", args, { stdio: "ignore" });
    const done = new Promise<number | null>((resolve, reject) => {
        child.once("error", reject);
        child.once("exit", resolve);
    });
    return { child, done };
};
const pause = () => new Promise(resolve => setTimeout(resolve, 10));
const results = [];
try {
    for (const [index, row] of fixture.cases.entries()) {
        const workspace = join(base, String(index)), ready = join(workspace, "ready"), release = join(workspace, "release");
        mkdirSync(workspace);
        writeFileSync(join(workspace, "source"), fixture.contents);
        const snapshot = await withCheckoutSnapshotV1({
            workspace, entries: ["source"], environment: { SEMIO_LANGUAGE: "en" },
            retention: { retained: 20, minimumFreeBytes: 0 },
        }, async snapshot => snapshot);
        const prune = () => pruneCheckoutSnapshotsV1({ workspace, retained: 0, minimumFreeBytes: 0, maximumTotalBytes: 0 });
        const task = ["tools", "exec", "--light", "node", "--", "-e", probe,
                      join(snapshot.root, "source"), ready, release, fixture.contents, String(row.exit)];
        const scope = (digest: string) => ["tools", "exec", "--light", "node", "--", "--experimental-strip-types",
                                         holder, workspace, digest, "--", ...task];
        if (row.mode === "held") {
            const wrong = snapshot.digest.slice(0, -1) + (snapshot.digest.endsWith("0") ? "1" : "0");
            if (await launch(scope(wrong)).done === 0 || existsSync(ready))
                throw Error("A mismatched full digest started the qualification");
            oracle.run("insert into custody values (?)", [snapshot.id]);
        }
        const run = launch(row.mode === "held" ? scope(snapshot.digest) : task);
        try {
            const deadline = Date.now() + 15000;
            while (!existsSync(ready) && run.child.exitCode === null && Date.now() < deadline) await pause();
            if (!existsSync(ready)) throw Error("Qualification child did not reach the protected interval");
            const during = await prune();
            if (during.length !== row.during || during.length !== removable())
                throw Error("Collector disagrees with child-lifetime custody");
            writeFileSync(release, "");
            if (await run.done !== row.exit) throw Error("Qualification exit status differs");
            oracle.run("delete from custody");
            const after = await prune();
            if (after.length !== row.after || existsSync(snapshot.root))
                throw Error("Qualification custody survived past child completion");
            const result = { mode: row.mode, exit: row.exit, during: during.length, after: after.length };
            console.log(JSON.stringify(result));
            results.push(result);
        } finally {
            if (run.child.exitCode === null) run.child.kill();
            await run.done;
        }
    }
    writeFileSync(join(generated, "routes", "qualification-source-lifetime.json"),
                  JSON.stringify({ fixture: fixture.schema, observed: results }, null, 2));
} finally {
    oracle.close();
    rmSync(base, { recursive: true, force: true });
}
