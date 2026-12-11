/** 🚦️ Holds one capacity reservation for the local Draw server and sequential acceptance workloads. */
import { strict as assert } from "node:assert";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import publication from "./diagnostic-draw-cores.json" with { type: "json" };

const [origin, component, locale, attempt = "", scenarioMode = "acceptance", shapeCount] = Bun.argv.slice(2);
const base = new URL(origin);
assert(base.protocol === "http:" && base.hostname === "127.0.0.1" && /^[0-9]+$/u.test(base.port));
assert(/^[a-f0-9]{64}$/u.test(component ?? "") && ["en", "de"].includes(locale));
assert.equal(component, publication.component, "The diagnostic must use its recorded prototype");
assert(!attempt || /^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(attempt));
assert(["acceptance", "ingress", "supplemental", "edits"].includes(scenarioMode));
assert(shapeCount === undefined || (scenarioMode === "edits" && /^[1-9][0-9]*$/u.test(shapeCount)));
const suffix = attempt ? `-${attempt}` : "";
const generated = join(import.meta.dir, "🗑️generated", "performance-dec10");
const lightBun = ["repo", "tools", "exec", "--light", "bun", "--"];
const serveScript = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts";
const env = { ...process.env, S_OS_PORT: base.port, DRAW_NATIVE_BUILD_MODE: "prototype", SEMIO_DEV_STALE_COMPONENT_POLICY: "serve" };
const spawn = (args: string[]) => Bun.spawn([...lightBun, ...args], { env, stdout: "inherit", stderr: "inherit", stdin: "ignore" });
const controller = new AbortController();
const stop = () => controller.abort();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
const host = spawn([join(import.meta.dir, "draw-native-dev.ts"), generated, `serve-combined-diagnostic${suffix}`, serveScript, "serve", "draw", "react", "prototype"]);
let acceptance: ReturnType<typeof spawn> | undefined;
const moduleUrl = (file: string) => new URL(["🔌️plugin-modules", "🖍️draw", file].map(encodeURIComponent).join("/"), base);
try {
    const receiptUrl = moduleUrl("🧾️receipt.json");
    const deadline = Date.now() + 300_000;
    for (;;) {
        controller.signal.throwIfAborted();
        const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(3000)]);
        const response = await fetch(receiptUrl, { signal, cache: "no-store" }).catch(() => undefined);
        if (response?.ok) {
            const receipt = await response.json() as { wasmSha256: string };
            assert.equal(receipt.wasmSha256, component, "Diagnostic host has a different component");
            break;
        }
        if (host.exitCode !== null) throw Error(`The Draw host exited (${host.exitCode}) before publishing a receipt at ${origin}`);
        if (Date.now() >= deadline) throw Error("The Draw host did not publish its receipt");
        await delay(500, undefined, { signal: controller.signal });
    }
    const terminate = () => acceptance?.kill("SIGTERM");
    controller.signal.addEventListener("abort", terminate, { once: true });
    try {
        let status = 0;
        const scenarios = {
            acceptance: [["combined", "vector-workloads"], ["edit", "productive-edits"]].map(([run,scenario]) => [join(import.meta.dir, "run-draw-workload.ts"), origin, component, `${run}${suffix}`, locale, scenario]),
            edits: [[join(import.meta.dir, "run-draw-workload.ts"), origin, component, `edit${suffix}`, locale, "productive-edits", ...shapeCount ? [shapeCount] : []]],
            ingress: [[join(import.meta.dir, "probe-repeat-svg-import.ts"), origin, locale, attempt]],
            supplemental: [
                [join(import.meta.dir, "probe-startup-phases.ts"), origin, locale, attempt, moduleUrl(publication.cores[0].name).href],
                [join(import.meta.dir, "group-selection-browser.mjs"), "--serve", origin, "--locale", locale, "--output", join(generated, `group-${attempt}-${locale}`)],
                [join(import.meta.dir, "probe-import-activity.mjs"), "--serve", origin, "--locale", locale, "--output", join(generated, `activity-${attempt}-${locale}`), "--exports", "1", "--activity", "--verify-pdf"],
            ],
        };
        for (const args of scenarios[scenarioMode as keyof typeof scenarios]) {
            controller.signal.throwIfAborted();
            acceptance = spawn(args);
            const result = await acceptance.exited;
            status ||= result;
        }
        for (const core of publication.cores) {
            const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(15000)]);
            const response = await fetch(moduleUrl(core.name), { signal, cache: "no-store" });
            assert(response.ok && response.body, `Missing Draw core ${core.name}`);
            const hash = new Bun.CryptoHasher("sha256");
            let bytes = 0;
            for await (const chunk of response.body) {
                bytes += chunk.byteLength;
                hash.update(chunk);
            }
            assert.deepEqual([bytes, hash.digest("hex")], [core.bytes, core.sha256], `Draw core changed during diagnostic: ${core.name}`);
        }
        console.log("Verified all three served Draw cores");
        process.exitCode = status;
    } finally {
        controller.signal.removeEventListener("abort", terminate);
    }
} finally {
    if (host.exitCode === null) host.kill("SIGTERM");
    await host.exited;
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
}
