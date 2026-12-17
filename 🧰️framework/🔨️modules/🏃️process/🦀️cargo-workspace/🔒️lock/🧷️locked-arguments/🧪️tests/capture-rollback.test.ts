import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ensureCargoLockV1, type CargoLockPortV1 } from "../../🟦️.ts";
import { captureOwnedCommandResultV1 } from "../../../../🎛️owned-execution/📥️capture/🟦️.ts";
import { createIssuedResourceControlV1, createScriptProcessEnvelope, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import cases from "./capture-rollback.json";

test("path-only capture is diagnostic and every failed child restores the original lock", async () => {
    const root = mkdtempSync(join(tmpdir(), "cargo-lock-capture-"));
    const database = new Database(":memory:");
    try {
        const manifest = join(root, "Cargo.toml"), lock = join(root, "Cargo.lock"), receipt = join(root, "receipt");
        const original = 'version = 4\n\n[[package]]\nname = "a"\nversion = "0.1.0"\n';
        const updated = original + '\n[[package]]\nname = "b"\nversion = "0.1.0"\n';
        writeFileSync(manifest, "[workspace]\n");
        for (const row of cases) {
            writeFileSync(lock, original);
            let probes = 0;
            const calls: { args: readonly string[]; capture: string | undefined }[] = [];
            const port: CargoLockPortV1 = {
                async run(args, capture) {
                    calls.push({ args, capture });
                    if (args[0] === "locate-project") return { status: 0, stdout: manifest + "\n", stderr: "" };
                    if (args[0] === "metadata" && args.includes("--no-deps")) return { status: 0, stdout: JSON.stringify({ packages: [{ manifest_path: manifest }] }), stderr: "" };
                    if (args[0] === "metadata") {
                        writeFileSync(lock, updated);
                        if (row.fault === "capture") throw new Error("capture failed after write");
                        return { status: 0, stdout: "elided", stderr: "" };
                    }
                    probes++;
                    if (probes === 1) return { status: 101, stdout: "", stderr: "error: lock file needs to be updated" };
                    if (row.fault === "verify") throw new Error("verification failed after write");
                    return { status: row.fault === "refuse" ? 101 : 0, stdout: "", stderr: "" };
                },
                async tryHold() { return { release() {} }; },
                async pause() {},
                report() {},
            };
            const result = await ensureCargoLockV1({ workspaceRoot: root, manifest, receiptDirectory: receipt, language: "en", offline: true, force: true }, port).then(() => true, () => false);
            const oracle = database.query("select ?1 = 'none' as success").get(row.fault) as { success: number };
            expect(result, row.name).toBe(row.success);
            expect(result, row.name).toBe(Boolean(oracle.success));
            expect(readFileSync(lock, "utf8"), row.name).toBe(row.success ? updated : original);
            const minimal = calls.filter(call => call.args[0] === "metadata" && !call.args.includes("--no-deps"));
            expect(minimal).toHaveLength(1);
            expect(minimal[0]!.capture).toBe("diagnostic");
            expect(calls.filter(call => call !== minimal[0]).every(call => call.capture === undefined)).toBe(true);
            if (row.success) expect(calls.some(call => call.args[0] === "metadata" && call.args.includes("--no-deps"))).toBe(true);
        }
    } finally { database.close(); rmSync(root, { recursive: true, force: true }); }
});

test("the actual owned capture elides unused metadata but refuses the same oversized strict listing", async () => {
    await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "test:lock-capture", maximumElapsedMilliseconds: 30000 }, { test: "lock-capture" }, Date.now()), async original => {
        const control = createIssuedResourceControlV1(original, "test:lock-capture-child", 30000);
        const source = "process.stdout.write('x'.repeat(40000));process.stderr.write('diagnostic')";
        const output = { maximumBytes: 4096, maximumLines: 16 };
        const elided = await captureOwnedCommandResultV1(process.execPath, ["-e", source], process.cwd(), { control, output: { ...output, overflow: "elide" } });
        expect(elided.status).toBe(0);
        expect(elided.stdout).toContain("characters elided");
        expect(elided.stderr).toBe("diagnostic");
        await expect(captureOwnedCommandResultV1(process.execPath, ["-e", source], process.cwd(), { control, output })).rejects.toThrow("output limit");
    });
});
