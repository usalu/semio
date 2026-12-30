/** 🎟️ Starts the audited lock command under an admitted retained grant after the previous run stops. */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const [batch, output, planPin, priorRun, challenge, ...rest] = process.argv.slice(2);
if (rest.length || !/^[a-z0-9]{2,6}$/u.test(batch ?? "") || !/^[a-z0-9]{2,8}$/u.test(output ?? "")
    || !/^[a-f0-9]{64}$/u.test(planPin ?? "") || !/^[0-9]{8}T[0-9]+Z-[0-9]+-[a-z0-9]+$/u.test(priorRun ?? "")
    || !/^[a-f0-9]{20}$/u.test(challenge ?? "")) throw new Error("Provide exact batch, output, plan pin, previous run and handoff token");
const ticket = fileURLToPath(new URL(".", import.meta.url));
const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const generated = join(ticket, "🗑️generated");
const planFile = join(generated, "overlay-batch-plan.json");
const marker = join(generated, "retained-lock-" + challenge + ".json");
const lockDirectory = join(generated, output!);
const planMatches = () => Bun.SHA256.hash(readFileSync(planFile), "hex") === planPin;

if (!planMatches() || existsSync(lockDirectory)) throw new Error("The audited source batch is no longer available for this reservation");
console.log(JSON.stringify({ retainedReady: true, batch, output, priorRun, marker }));
const deadline = Date.now() + 70000;
while (!existsSync(marker) && Date.now() < deadline) await Bun.sleep(200);
if (!existsSync(marker)) throw new Error("Retained reservation released without changing the existing run");
const witness = JSON.parse(readFileSync(marker, "utf8"));
if (witness.challenge !== challenge || witness.priorRun !== priorRun || witness.planPin !== planPin || !planMatches() || existsSync(lockDirectory)) {
  throw new Error("Retained handoff no longer matches the audited source batch");
}
const prior = Bun.spawnSync({ cmd: ["repo", "run-record", "show", priorRun!, "--json"], cwd: root, stdout: "pipe", stderr: "inherit" });
if (prior.exitCode !== 0 || JSON.parse(prior.stdout.toString()).exitCode !== 130) {
  throw new Error("The earlier owned lock run has not stopped");
}
const verify = Bun.spawnSync({ cmd: ["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "verify-batch-lock-1438.ts"), batch!, "sources", planPin!], cwd: root, stdout: "inherit", stderr: "inherit" });
if (verify.exitCode !== 0) throw new Error("The audited source batch changed before handoff");

const directories = ["01", "02", "03", "04", "05", "06"].map(part => join(generated, batch!, part));
const child = Bun.spawn(["repo", "stage", "lock", lockDirectory, "--json", "--batch", "--online", "--resync", "--", ...directories], {
  cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit",
});
process.exitCode = await child.exited;
