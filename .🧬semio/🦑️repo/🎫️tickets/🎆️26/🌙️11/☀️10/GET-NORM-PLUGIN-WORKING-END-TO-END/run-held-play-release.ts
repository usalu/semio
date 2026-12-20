import assert from "node:assert/strict";
import { buildCapacityAskV1, requireRanHereV1, withBuildCapacityV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import { realpath } from "node:fs/promises";
import { readLiveHostCapacityReservationV1, readLiveHostGrantV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import { sizeHostRequestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import { BUILD_HOST_CAPACITY_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { snapshotEffectiveLimitsV1, snapshotRunV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import { snapshotPlanRootsV1, snapshotReadHeldV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts";
import { snapshotPinV1, snapshotSourceLaneV1, snapshotSourceLimitsV1, snapshotSourcePlanV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🟦️.ts";
import { snapshotReuseKeyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔁️reuse/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const play = "🏢️semio-tech/🎡️play";
const script = join(play, "🔨️modules/📦️site/📜️script.ts");
const target = "@semio-tech/semio-tech-play:accept-release-norms";
const environment = { ...process.env, SEMIO_BUILD_MODE: "release", SEMIO_BUILD_TOOL: "semio", SEMIO_OFFLOAD: "never", NATIVE_EXEC_TARGET: target };
const admitted = process.argv[2] === "--admitted";
const args = process.argv.slice(admitted ? 3 : 2);
const releaseArgs = ["run", target, "--configuration=release", "--parallel=1"];

if (admitted) {
    assert.ok(args[0] !== "--held" && args[0] !== "--held-probe" && args[0] !== "--plan" && args[0] !== "--probe");
    const policy = BUILD_HOST_CAPACITY_POLICY_V1;
    const grant = readLiveHostCapacityReservationV1(environment, policy);
    assert.ok(grant, "Original held release run grant required before source capture");
    const row = readLiveHostGrantV1(environment, grant.id, policy);
    const ask = buildCapacityAskV1(releaseArgs, environment, policy);
    const request = ask && sizeHostRequestV1(policy, { id: grant.id, ...ask, environment });
    assert.ok(row?.operation === "run" && row.label === target && request?.minimumMegabytes
        && grant.reservedMegabytes >= request.minimumMegabytes && grant.cpu >= request.cpuPerJob,
        "Exact Play Norm release reservation required before source capture");
}

if (args[0] === "--held" || args[0] === "--held-probe") {
    const source = await snapshotPlanRootsV1(environment, process.env.SEMIO_WORKSPACE_ROOT ?? root);
    assert.equal(source.root, root);
    assert.ok(source.snapshot && snapshotReadHeldV1(source.snapshot, source.root));
    const cwd = join(source.snapshot.root, play);
    assert.equal(await realpath(process.cwd()), await realpath(source.snapshot.root));
    assert.equal(await realpath(args[1]!), await realpath(join(source.snapshot.root, script)));
    assert.deepEqual(args.slice(2), ["accept-release-norms"]);
    if (args[0] === "--held-probe") {
        console.log(JSON.stringify({ root: source.root, held: source.snapshot.root, digest: source.snapshot.digest }));
        process.exit(0);
    }
    const wrapper = fileURLToPath(new URL("./native-exec.ts", import.meta.url));
    const child = Bun.spawn(["repo", wrapper, cwd, args[1]!, ...args.slice(2)], { cwd: root, env: environment, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
    const forward = () => child.kill("SIGTERM");
    process.on("SIGTERM", forward);
    try { process.exitCode = await child.exited; }
    finally { process.off("SIGTERM", forward); }
} else {
    const planOnly = args[0] === "--plan";
    const probe = args[0] === "--probe";
    const pin = planOnly ? undefined : probe ? args[1] : args[0];
    assert.ok(args.length <= (probe ? 2 : 1) && (pin === undefined ? !probe : snapshotPinV1(pin)));
    const operation = ["run", target];
    const plan = snapshotSourcePlanV1({ root, operation, environment });
    assert.ok(plan?.kind === "snapshot");
    const retain = { key: snapshotReuseKeyV1(plan.task, plan.roots), task: plan.task, roots: plan.roots, pin, explicit: pin !== undefined };
    const lane = snapshotSourceLaneV1(plan.roots);
    if (planOnly) {
        console.log(JSON.stringify({ operation, plan, retain, lane }));
        process.exit(0);
    }
    const capture = async () => {
        const result = await snapshotRunV1({ root, cwd: root, operation, mode: "root", entry: join(root, script), arguments: ["accept-release-norms"], environment, required: true, publish: plan.outputs, retain, lane }, { repoCommand: ["repo", fileURLToPath(import.meta.url), probe ? "--held-probe" : "--held"] }, snapshotSourceLimitsV1(snapshotEffectiveLimitsV1(root), plan.roots));
        assert.equal(result.kind, "spawned");
        return result.code;
    };
    if (probe || admitted) process.exitCode = await capture();
    else {
        const controller = new AbortController();
        const handlers = (["SIGINT", "SIGTERM"] as const).map(name => [name, () => controller.abort(name)] as const);
        for (const [name, handler] of handlers) process.on(name, handler);
        const control = {
            signal: controller.signal,
            remainingMilliseconds: () => null,
            publish: () => undefined,
            yieldContinuation: () => new Promise<void>(done => setImmediate(done)),
        };
        try {
            process.exitCode = requireRanHereV1(await withBuildCapacityV1(releaseArgs, environment, async ({ handle }) => {
                assert.ok(handle && !handle.bypassed, "Original held release run grant required");
                const child = Bun.spawn(["repo", fileURLToPath(import.meta.url), "--admitted", ...args], {
                    cwd: root, env: { ...environment, ...handle.environment }, stdin: "inherit", stdout: "inherit", stderr: "inherit",
                });
                const stop = () => child.kill(controller.signal.reason === "SIGINT" ? "SIGINT" : "SIGTERM");
                controller.signal.addEventListener("abort", stop, { once: true });
                if (controller.signal.aborted) stop();
                try { return await child.exited; }
                finally { controller.signal.removeEventListener("abort", stop); }
            }, { cwd: root, repositoryRoot: root, control }));
        } catch (error) {
            if (!controller.signal.aborted) throw error;
            process.exitCode = controller.signal.reason === "SIGINT" ? 130 : 143;
        } finally {
            for (const [name, handler] of handlers) process.off(name, handler);
        }
    }
}
