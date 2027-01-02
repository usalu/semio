/** 🧷️ Keeps the issued Raster source generation alive through browser acceptance and staging. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { join } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [root, digest, descriptor, cache, checkout, label, frontendRoot, frontendDigest] = process.argv.slice(2);
const digestPattern = /^[a-f0-9]{64}$/u;
if (![8, 10].includes(process.argv.length) || !root || !digest || !digestPattern.test(digest) || !descriptor || !cache || !checkout || !label
    || (process.argv.length === 10 && (!frontendRoot || !frontendDigest || !digestPattern.test(frontendDigest)))) {
    throw Error("Exact descriptor cut and Pages destination required");
}
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
    await withExistingCheckoutSnapshotV1(process.cwd(), root, controller.signal, async snapshot => {
        if (snapshot.digest !== digest) throw Error("Managed Raster checkout differs from the descriptor cut");
        const run = async () => {
            const continuation = join(import.meta.dir, "continue-raster-registered-release.py");
            const frontend = frontendRoot && frontendDigest ? ["--frontend-root", frontendRoot, "--frontend-digest", frontendDigest] : [];
            const child = spawn("repo", ["tools", "exec", "--light", "python", "--", continuation, descriptor, cache, checkout, label, "--held-digest", digest, ...frontend], {
                stdio: "inherit",
            });
            const stop = () => child.kill("SIGINT");
            controller.signal.addEventListener("abort", stop, { once: true });
            if (controller.signal.aborted) stop();
            try {
                const [status] = await once(child, "close");
                controller.signal.throwIfAborted();
                if (status !== 0) throw Error(`The retained Raster release exited with status ${status}`);
            } finally {
                controller.signal.removeEventListener("abort", stop);
            }
        };
        if (frontendRoot && frontendDigest && frontendDigest !== digest) {
            await withExistingCheckoutSnapshotV1(process.cwd(), frontendRoot, controller.signal, async frontend => {
                if (frontend.digest !== frontendDigest) throw Error("Managed frontend source differs from the release selection");
                await run();
            });
        } else {
            if (frontendRoot && frontendRoot !== root) throw Error("Exact shared source root required");
            await run();
        }
    });
} finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
}
