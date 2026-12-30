const cut = Bun.file(".cache/f/replica-cut.json");
const request = globalThis.process.argv.slice(2);
const command = request.length === 0
  ? ["repo", "fleet", "run", "--on", "any", "--seconds=60", "leases", "status", "--json"]
  : ["repo", "fleet", "run", ...request];
const wait = Number(globalThis.process.env.BEM_FLEET_CUT_WAIT_MS ?? 55_000);
if (!Number.isSafeInteger(wait) || wait < 500) throw new Error("BEM_FLEET_CUT_WAIT_MS must be an integer of at least 500");
const deadline = Date.now() + wait;
let age: number | null = null;
while (Date.now() < deadline) {
  const observation = await cut.json().catch(() => null);
  age = typeof observation?.wallMs === "number" ? Date.now() - observation.wallMs : null;
  if (age !== null && age >= 0 && age < 15_000) {
    console.log(`Fleet dispatch at cut age ${age} ms`);
    const process = Bun.spawn(command, {stdout: "inherit", stderr: "inherit"});
    globalThis.process.exitCode = await process.exited;
    break;
  }
  await Bun.sleep(500);
}
if (Date.now() >= deadline && globalThis.process.exitCode === undefined) {
  console.log(`No fresh replica cut observed within the probe window. Last age: ${age ?? "unavailable"} ms`);
  globalThis.process.exitCode = 2;
}
