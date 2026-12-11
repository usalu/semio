/** ⏳️ Runs a single fresh browser smoke check once the owned Draw component driver reports success. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

const [buildLog, stage, stagedDirectory, previous, port, locale, attempt] = Bun.argv.slice(2);
assert(buildLog && stagedDirectory && /^[a-z0-9-]+$/u.test(stage ?? "") && /^[a-f0-9]{64}$/u.test(previous ?? ""));
assert(/^[0-9]+$/u.test(port ?? "") && ["en", "de"].includes(locale ?? "") && /^[a-z0-9-]+$/u.test(attempt ?? ""));
const until = Date.now() + 1_800_000;
const receiptFile = Bun.file(join(stagedDirectory, "🧾️receipt.json"));
let component: string | undefined;
while (Date.now() < until) {
    const file = Bun.file(buildLog);
    if (await file.exists()) {
        const output = await file.slice(Math.max(0, file.size - 16384)).text();
        const result = output.match(new RegExp("^\\[DEBUG\\] Draw native " + stage + " (\\d+)$", "mu"));
        if (result) {
            assert.equal(result[1], "0", "Draw component build failed");
            const receipt = await receiptFile.json() as {pluginId?: string; profile?: string; wasmSha256?: string; sourceTreeDigest?: string};
            assert(receipt.pluginId === "draw" && receipt.profile === "prototype");
            assert(receipt.wasmSha256 && /^[a-f0-9]{64}$/u.test(receipt.wasmSha256) && receipt.wasmSha256 !== previous);
            assert(receipt.sourceTreeDigest && /^[a-f0-9]{64}$/u.test(receipt.sourceTreeDigest));
            component = receipt.wasmSha256;
            console.log("New staged Draw publication", component, receipt.sourceTreeDigest);
            break;
        }
    }
    await delay(2000);
}
assert(component, "The fresh Draw component driver did not complete before the browser deadline");
const browser = Bun.spawn([
    "repo", "capacity", "run", "--memory=3200", "--cpu=2", "--jobs=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--",
    join(import.meta.dir, "run-fresh-draw-browser.ts"), `http://127.0.0.1:${port}/`, resolve(stagedDirectory),
    component, locale!, attempt!, "mixed-intake", "mixed-first",
], { stdin:"ignore", stdout:"inherit", stderr:"inherit" });
const stop = () => browser.kill("SIGTERM");
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
try { process.exitCode = await browser.exited; }
finally { process.off("SIGTERM", stop); process.off("SIGINT", stop); }
