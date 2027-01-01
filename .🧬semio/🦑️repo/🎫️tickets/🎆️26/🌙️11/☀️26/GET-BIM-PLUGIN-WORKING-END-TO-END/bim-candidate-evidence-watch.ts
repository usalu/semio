import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { open, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";

const digest = /^[a-f0-9]{64}$/u;
type Run = { id: string; pid: number; command: string; state: string; exitCode?: number };
type Handoff = { status: "candidate-artifacts-ready"; sourcePin: string; reportPin: string; reviewPin: string; selectionPin: string };

export function readCandidateArtifactHandoff(log: string): Handoff {
    const rows = log.split("\n").filter(line => line.startsWith('{"status":"candidate-artifacts-ready",'));
    assert.equal(rows.length, 1, "Candidate continuation must publish one handoff");
    const result = JSON.parse(rows[0]!) as Handoff;
    assert.ok([result.sourcePin, result.reportPin, result.reviewPin, result.selectionPin].every(pin => typeof pin === "string" && digest.test(pin)), "Invalid candidate handoff pins");
    return result;
}

type EvidencePorts = {
    readRun(): Promise<Run>;
    readHandoff(): Promise<Handoff>;
    sourcePin(): Promise<string>;
    selectionPin(): Promise<string>;
    wait(): Promise<void>;
    start(sourcePin: string): Promise<void>;
};

/** Watches one exact candidate continuation before running the existing guarded evidence entry point. */
export async function watchCandidateEvidence(id: string, signal: AbortSignal, ports: EvidencePorts) {
    assert.match(id, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
    for (;;) {
        signal.throwIfAborted();
        const run = await ports.readRun();
        assert.ok(run.id === id && run.pid === Number(id.split("-")[1]) && run.command.includes("/bim-lock-continuation.ts "), "Unrecognized candidate continuation");
        if (run.state === "finished") {
            assert.equal(run.exitCode, 0, "Candidate continuation failed");
            break;
        }
        assert.equal(run.state, "running", "Candidate continuation is inactive");
        await ports.wait();
    }
    const result = await ports.readHandoff();
    const [source, selection] = await Promise.all([ports.sourcePin(), ports.selectionPin()]);
    assert.equal(source, result.sourcePin, "Candidate source receipt changed");
    assert.equal(selection, result.selectionPin, "Candidate source selection changed");
    signal.throwIfAborted();
    await ports.start(result.sourcePin);
    return result.sourcePin;
}

async function tail(path: string) {
    const file = await open(path, "r");
    try {
        const { size } = await file.stat();
        const start = Math.max(0, size - 64 * 1024);
        const { buffer, bytesRead } = await file.read(Buffer.alloc(size - start), 0, size - start, start);
        return buffer.subarray(0, bytesRead).toString("utf8");
    } finally {
        await file.close();
    }
}

async function main(args: string[]) {
    const [id, ...rest] = args;
    assert.ok(id && !rest.length && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(id), "Provide one exact candidate continuation run ID");
    const root = join(import.meta.dirname, "🗑️generated");
    const dir = join(process.cwd(), ".cache/f/runs", id);
    const controller = new AbortController();
    const signal = controller.signal;
    const stop = () => controller.abort(new Error("Candidate evidence watch cancelled"));
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    try {
        const source = await withBimContinuationLeaseV1(join(root, "bim-candidate-evidence-watch-owner"), () =>
            watchCandidateEvidence(id, signal, {
                async readRun() {
                    const path = join(dir, "run.json");
                    const readRun = async () => JSON.parse(await readFile(path, "utf8")) as Run;
                    const run = await readRun();
                    assert.ok(run.id === id && run.pid === Number(id.split("-")[1]), "Unrecognized candidate continuation");
                    if (run.state === "running") {
                        try { process.kill(run.pid, 0); }
                        catch (error) {
                            if ((error as NodeJS.ErrnoException).code !== "EPERM") {
                                const latest = await readRun();
                                if (latest.state !== "running") return latest;
                                throw new Error("Candidate continuation has no live process", { cause: error });
                            }
                        }
                    }
                    return run;
                },
                async readHandoff() { return readCandidateArtifactHandoff(await tail(join(dir, "output.log"))); },
                async sourcePin() { return Bun.SHA256.hash(await readFile(join(root, "bim-candidate-source-release.json")), "hex"); },
                async selectionPin() { return Bun.SHA256.hash(await readFile(join(root, "bim-lock-continuation-selection.json")), "hex"); },
                wait: () => delay(15_000, undefined, { signal }),
                async start(pin) {
                    const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(import.meta.dirname, "bim-candidate-evidence.ts"), pin], { signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
                    const status = await new Promise<number | null>((resolve, reject) => {
                        child.once("error", reject);
                        child.once("close", resolve);
                    });
                    assert.equal(status, 0, "Guarded candidate evidence failed");
                },
            }));
        console.log(JSON.stringify({ status: "candidate-evidence-ready", sourcePin: source }));
    } finally {
        process.off("SIGINT", stop);
        process.off("SIGTERM", stop);
    }
}

if (import.meta.main) await main(process.argv.slice(2));
