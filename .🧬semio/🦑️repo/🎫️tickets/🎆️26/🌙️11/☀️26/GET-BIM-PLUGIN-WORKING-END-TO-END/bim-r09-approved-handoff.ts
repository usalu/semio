import assert from "node:assert/strict";
import { readFile, lstat } from "node:fs/promises";
import { spawn } from "node:child_process";
import { join } from "node:path";
import { runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import { establishedNativeFollowups, successorSourceLayers } from "./bim-release-successor.ts";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";

const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const folder = import.meta.dirname, root = join(folder, "🗑️generated");
const [reportPin, ...extra] = process.argv.slice(2);
assert.ok(reportPin && /^[a-f0-9]{64}$/u.test(reportPin) && extra.length === 0, "Provide the accepted report pin");
const selectionPin = "1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const inventoryPin = "f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a";
const resolver = "20261231T160934492Z-52946-eoa579";
const controller = new AbortController();
const { signal } = controller;
const stop = () => controller.abort(new Error("BIM approved handoff cancelled"));
process.once("SIGINT", stop);
process.once("SIGTERM", stop);

async function read(path: string) {
    signal.throwIfAborted();
    try {
        assert.ok((await lstat(path)).isFile(), "Expected an owned physical file");
        return await readFile(path, { signal });
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
        throw error;
    }
}

async function execute(script: string, args: string[]) {
    signal.throwIfAborted();
    const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(folder, script), ...args],
        { signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
    const status = await new Promise<number | null>((resolve, reject) => {
        child.once("error", reject);
        child.once("close", resolve);
    });
    assert.equal(status, 0, "BIM stage failed: " + script);
}

try {
    await withBimContinuationLeaseV1(join(root, "bim-lock-continuation-owner"), async () => {
        const run = await read(join(process.cwd(), ".cache", "f", "runs", resolver, "run.json"));
        assert.ok(run, "Native resolver receipt is missing");
        const native = JSON.parse(run.toString("utf8"));
        assert.ok(native.id === resolver && native.state === "finished" && native.exitCode === 0, "Native resolver did not finish");
        const selection = await read(join(root, "bim-release-selection-r09.json"));
        assert.ok(selection && sha(selection) === selectionPin, "Unexpected r09 selection");
        const { anchorPin, reviewPin } = JSON.parse(selection.toString("utf8"));
        const reportPath = join(root, "bim-lock-verification-frozen-anw-pre-landing.json");
        const report = await read(reportPath);
        assert.ok(report && sha(report) === reportPin, "Accepted report changed");
        assert.equal(JSON.parse(report.toString("utf8")).nativeCustody?.id, resolver, "Report belongs to another native run");
        const layers = successorSourceLayers(folder, reviewPin).map(layer =>
            layer.output === join(root, "bim-candidate-source-outline.json") ?
                { ...layer, review: join(root, "bim-release-review-r09.json") } : layer);
        const source = await runBimSourceHandoffV1({
            root, anchorPath: join(root, "anw-source.json"), anchorPin, reportPath, reportPin,
            reviewPin: inventoryPin, followups: establishedNativeFollowups, layers, signal,
        }, { read, execute });
        console.log(JSON.stringify({ status: "candidate-source-ready", sourcePin: source.pin, reportPin, selectionPin }));
        await execute("bim-candidate-artifacts.ts", [source.pin]);
        console.log(JSON.stringify({ status: "candidate-artifacts-ready", sourcePin: source.pin, reportPin, reviewPin: inventoryPin, selectionPin }));
        await execute("bim-candidate-evidence.ts", [source.pin]);
        console.log(JSON.stringify({ status: "candidate-evidence-ready", sourcePin: source.pin }));
    });
} finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
}
