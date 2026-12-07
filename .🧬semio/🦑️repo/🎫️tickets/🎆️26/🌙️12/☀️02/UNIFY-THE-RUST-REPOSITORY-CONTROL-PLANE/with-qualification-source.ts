import { spawn } from "node:child_process";
import { constants } from "node:os";
import { join, resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [workspace, source, separator, ...argv] = process.argv.slice(2);
if (!workspace || !/^[a-f0-9]{64}$/.test(source ?? "") || separator !== "--" || argv.length === 0)
    throw Error("Expected workspace, full Source digest and Repo arguments");
const origin = resolve(workspace);
const controller = new AbortController();
let active: ReturnType<typeof spawn> | undefined;
const interrupt = () => cancel("SIGINT");
const terminate = () => cancel("SIGTERM");

/** 🛑 Forward cancellation and keep custody until the scoped child exits. */
function cancel(signal: NodeJS.Signals) {
    controller.abort(Error(`Qualification cancelled by ${signal}`));
    active?.kill(signal);
}

process.once("SIGINT", interrupt);
process.once("SIGTERM", terminate);
try {
    process.exitCode = await withExistingCheckoutSnapshotV1(
        origin, join(origin, ".cache", "s", source.slice(0, 12)), controller.signal, async snapshot => {
            if (snapshot.digest !== source) throw Error("Qualification Source digest differs from the held generation");
            controller.signal.throwIfAborted();
            return await new Promise<number>((resolveExit, reject) => {
                active = spawn("repo", argv, { stdio: "inherit", env: { ...process.env, SEMIO_QUALIFICATION_SOURCE_HELD: source } });
                active.once("error", reject);
                active.once("exit", (code, signal) => resolveExit(code ?? 128 + (signal ? constants.signals[signal] : 1)));
            });
        });
} finally {
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", terminate);
}
