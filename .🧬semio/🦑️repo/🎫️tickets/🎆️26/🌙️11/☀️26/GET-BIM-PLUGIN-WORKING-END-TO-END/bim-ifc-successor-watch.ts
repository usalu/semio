import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const digest = /^[a-f0-9]{64}$/u;
const reportPin = "63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const approvedSelection = "1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const successorLauncher = "25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b";
type Run = Readonly<{ id: string; version: number; pid: number; state: string; command: string; exitCode?: number }>;
type Ports = Readonly<{
    readRun(): Promise<Run>;
    alive(pid: number): Promise<boolean>;
    wait(): Promise<void>;
    preflight(): Promise<string>;
    launch(previewPin: string): Promise<void>;
}>;

/** ⏳ Releases the corrected IFC handoff only after the actual approved r09 job completes. */
export async function watchBimIfcSuccessorV1({ id, command, signal }: {
    id: string; command: string; signal: AbortSignal;
}, ports: Ports): Promise<string> {
    assert.match(id, runId);
    const pid = Number(id.split("-")[1]);
    const recorded = async () => {
        signal.throwIfAborted();
        const run = await ports.readRun();
        assert.ok(run.version === 1 && run.id === id && run.pid === pid, "Unexpected r09 run identity");
        assert.ok(typeof run.command === "string" && run.command.replaceAll("\\", "/").includes("/bim-r09-approved-handoff.ts " + reportPin.slice(0, 20)) &&
            command.startsWith(run.command.replaceAll("\\", "/")), "Unexpected r09 run command");
        return run;
    };
    let run = await recorded();
    while (run.state === "running") {
        if (!await ports.alive(pid)) {
            run = await recorded();
            assert.notEqual(run.state, "running", "Approved r09 handoff has no live process");
            break;
        }
        await ports.wait();
        run = await recorded();
    }
    assert.ok(run.state === "finished" && run.exitCode === 0, "Approved r09 handoff failed or did not finish");
    signal.throwIfAborted();
    const pin = await ports.preflight();
    assert.match(pin, digest, "Expected the verified IFC-preview receipt SHA-256");
    signal.throwIfAborted();
    await ports.launch(pin);
    return pin;
}

async function main(args: string[]) {
    const [id, ...extra] = args;
    assert.ok(id && !extra.length && runId.test(id), "Provide the exact approved r09 managed run ID");
    const folder = import.meta.dirname, root = join(folder, "🗑️generated"), workspace = process.cwd();
    const runner = join(folder, "bim-r09-approved-handoff.ts"), successor = join(folder, "bim-ifc-successor-handoff.ts");
    const command = "repo tools exec --light bun -- ./" + relative(workspace, runner).replaceAll("\\", "/") + " " + reportPin;
    const runFile = join(workspace, ".cache", "f", "runs", id, "run.json");
    const controller = new AbortController(), { signal } = controller;
    const stop = () => controller.abort(new Error("IFC successor watch cancelled"));
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    const read = async (path: string) => {
        signal.throwIfAborted();
        const info = await lstat(path);
        assert.ok(info.isFile() && info.size <= 1_048_576, "Expected a bounded physical handoff record");
        return readFile(path, { signal });
    };
    const hash = async (path: string) => Bun.SHA256.hash(await read(path), "hex");
    try {
        const { withBimContinuationLeaseV1 } = await import("./bim-lock-continuation.ts");
        const previewPin = await withBimContinuationLeaseV1(join(root, "bim-ifc-successor-watch-owner"), async () => {
            assert.equal(await hash(join(root, "bim-release-selection-r09.json")), approvedSelection, "Approved r09 selection changed");
            console.log(JSON.stringify({ status: "waiting-r09", run: id }));
            return watchBimIfcSuccessorV1({ id, command, signal }, {
                async readRun() { return JSON.parse((await read(runFile)).toString("utf8")) as Run; },
                async alive(pid) {
                    try { process.kill(pid, 0); return true; }
                    catch (error) {
                        if ((error as NodeJS.ErrnoException).code === "EPERM") return true;
                        if ((error as NodeJS.ErrnoException).code === "ESRCH") return false;
                        throw error;
                    }
                },
                wait: () => delay(45_000, undefined, { signal }),
                async preflight() {
                    assert.equal(await hash(successor), successorLauncher, "Guarded IFC handoff launcher changed");
                    const { inspectBimIfcSuccessorActualV1 } = await import("./bim-ifc-successor-handoff.ts");
                    const pin = await hash(join(root, "bim-candidate-source-ifc-preview.json"));
                    const result = await inspectBimIfcSuccessorActualV1(pin, signal);
                    assert.equal(result.status, "preflight-only", "Corrected IFC handoff prerequisites are unavailable");
                    return pin;
                },
                async launch(pin) {
                    assert.equal(await hash(successor), successorLauncher, "Guarded IFC handoff launcher changed");
                    console.log(JSON.stringify({ status: "starting-ifc-successor", previewPin: pin }));
                    const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", successor, pin], {
                        signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" },
                    });
                    const status = await new Promise<number | null>((done, fail) => {
                        child.once("error", fail);
                        child.once("close", done);
                    });
                    assert.equal(status, 0, "Guarded IFC successor failed");
                },
            });
        });
        console.log(JSON.stringify({ status: "guarded-ifc-watch-complete", previewPin }));
    } finally {
        process.off("SIGINT", stop);
        process.off("SIGTERM", stop);
    }
}

if (import.meta.main) await main(process.argv.slice(2));
