import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readdir, mkdir } from "node:fs/promises";
import { basename, join } from "node:path";
import fixture from "./watch-draw-cut-owner.fixture.json";
import { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, checkoutSnapshotProtocolV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

test("the Draw watcher rejects an existing cut referenced only by its launch log", async () => {
    const base = checkoutSnapshotBaseV1(process.cwd());
    const owners = checkoutSnapshotProtocolV1().holdersName;
    let referenced: string | undefined;
    for (const entry of await readdir(base, { withFileTypes: true })) {
        if (!entry.isDirectory()) continue;
        const path = join(base, entry.name);
        const snapshot = Bun.file(join(path, ".snapshot.json"));
        if (!await snapshot.exists()) continue;
        const { digest } = await snapshot.json();
        if (typeof digest === "string" && /^[a-f0-9]{64}$/u.test(digest) && checkoutSnapshotIdV1(digest) === basename(path)) {
            referenced = path;
            break;
        }
    }
    expect(referenced).toBeDefined();
    const held = await Bun.file(join(base, owners, basename(referenced!), String(process.pid))).exists();
    expect(held).toBe(fixture.launchOwnerHoldsReferencedCut);
    const db = new Database(":memory:");
    const oracle = db.query("SELECT ? = 1 AS shouldObserve").get(Number(held)) as { shouldObserve: number };
    db.close();
    expect(Boolean(oracle.shouldObserve)).toBe(fixture.shouldObserveReferencedCut);
    const generated = join(import.meta.dir, "🗑️generated");
    await mkdir(generated, { recursive: true });
    const log = join(generated, "watch-owner.log");
    await Bun.write(log, referenced + "/Cargo.toml\n");
    const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
        join(import.meta.dir, "watch-draw-cut.ts"), "watch-owner-check", log,
        String(process.pid), "http://127.0.0.1:6554/"],
    { stdout: "pipe", stderr: "pipe" });
    const stdout = new Response(child.stdout).text();
    const stderr = new Response(child.stderr).text();
    await Bun.sleep(4000);
    child.kill("SIGINT");
    await child.exited;
    const output = (await stdout) + (await stderr);
    expect(output).toContain("Watching Draw launch " + process.pid);
    expect(output.includes("Launch cut ")).toBe(fixture.shouldObserveReferencedCut);
}, 20000);
