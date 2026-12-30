const cutPath = ".cache/f/replica-cut.json";
const watchMs = Number(process.env.SEMIO_LOWPOLY_CUT_WATCH_MS ?? 180_000);
if (!Number.isSafeInteger(watchMs) || watchMs <= 0) throw new Error("The replica watch duration must be a positive number of milliseconds.");
const deadline = Date.now() + watchMs;
let nextReport = 0;
for (;;) {
    const now = Date.now();
    const cut = await Bun.file(cutPath).json().catch(() => undefined);
    const age = cut && typeof cut.wallMs === "number" ? Math.abs(now - cut.wallMs) : Infinity;
    if (age <= 12_000) {
        console.log("The live replica cut is %d ms old.", age);
        break;
    }
    if (now >= deadline) {
        console.error("The replica did not publish a fresh cut within %d seconds.", Math.round(watchMs / 1000));
        process.exit(2);
    }
    if (now >= nextReport) {
        console.log("Awaiting the replica cut. Last stamp age %d seconds.", Math.round(age / 1_000));
        nextReport = now + 30_000;
    }
    await Bun.sleep(1_000);
}
const child = Bun.spawn(["repo", "--tool=semio", "fleet", "run", ...process.argv.slice(2)], {
    env: { ...process.env, SEMIO_HOST_CAPACITY: undefined, SEMIO_FLEET_RUN_FALLBACK: "off" },
    stdin: "inherit",
    stdout: "inherit",
    stderr: "inherit",
});
process.exit(await child.exited);
