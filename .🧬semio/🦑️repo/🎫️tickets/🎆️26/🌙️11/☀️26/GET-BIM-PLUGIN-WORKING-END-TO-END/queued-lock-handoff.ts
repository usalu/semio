/** 🧭 Takes an exact staged lock handoff only after repo admits its retained reservation. */
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const root = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const generated = join(ticket, "🗑️generated");
const digest = /^[a-f0-9]{64}$/u;

export function readLockHandoff(bytes: string, token: string) {
  const descriptor = JSON.parse(bytes);
  if (!descriptor || Object.keys(descriptor).sort().join() !== "closure,output,planPin,source,token,version"
      || descriptor.version !== 1 || descriptor.token !== token || !/^[a-f0-9]{20}$/u.test(token)
      || typeof descriptor.source !== "string" || !/^[a-z0-9]{2,6}$/u.test(descriptor.source)
      || typeof descriptor.output !== "string" || !/^[a-z0-9]{2,8}$/u.test(descriptor.output)
      || descriptor.source === descriptor.output || typeof descriptor.planPin !== "string" || !digest.test(descriptor.planPin)
      || typeof descriptor.closure !== "string" || !digest.test(descriptor.closure)) {
    throw new Error("Lock handoff must identify exact source, output and plan");
  }
  return descriptor as { source: string; output: string; planPin: string; closure: string };
}

if (import.meta.main) {
  const [token, priorRun, ...rest] = process.argv.slice(2);
  if (rest.length || !/^[a-f0-9]{20}$/u.test(token ?? "") || !/^[0-9]{8}T[0-9]+Z-[0-9]+-[a-z0-9]+$/u.test(priorRun ?? "")) {
    throw new Error("Provide the unique handoff token and settled previous run");
  }
  const prior = Bun.spawnSync({ cmd: ["repo", "run-record", "show", priorRun!, "--json"], cwd: root, stdout: "pipe", stderr: "inherit" });
  if (prior.exitCode !== 0 || JSON.parse(prior.stdout.toString()).exitCode !== 130) {
    throw new Error("The earlier owned lock run has not stopped");
  }

  const marker = join(generated, "queued-lock-" + token + ".json");
  console.log(JSON.stringify({ retainedReady: true, marker }));
  const deadline = Date.now() + 120000;
  while (!existsSync(marker) && Date.now() < deadline) await Bun.sleep(200);
  if (!existsSync(marker)) throw new Error("Reservation released without a reviewed source handoff");
  const markerInfo = lstatSync(marker);
  if (!markerInfo.isFile() || markerInfo.isSymbolicLink() || markerInfo.size > 1024) throw new Error("Invalid lock handoff file");
  const { source, output, planPin, closure } = readLockHandoff(readFileSync(marker, "utf8"), token!);
  const lockDirectory = join(generated, output);
  if (existsSync(lockDirectory)) throw new Error("Lock output already exists");

  const checked = Bun.spawnSync({
    cmd: ["repo", "tools", "exec", "--light", "bun", "--", join(ticket, "verify-batch-lock-1438.ts"), source, "sources", planPin],
    cwd: root, stdout: "pipe", stderr: "inherit",
  });
  const result = checked.stdout.toString();
  console.log(result.trim());
  const proofLine = result.split("\n").find(line => line.startsWith('{"planPin":'));
  const check = proofLine ? JSON.parse(proofLine) : undefined;
  if (checked.exitCode !== 0 || !check || check.planPin !== planPin || check.closure !== closure || !check.sourceEntries || !check.managedLocks) {
    throw new Error("The verified source handoff changed before the resolver started");
  }

  const parts = ["01", "02", "03", "04", "05", "06"].map(part => join(generated, source, part));
  const child = Bun.spawn(["repo", "stage", "lock", lockDirectory, "--json", "--batch", "--online", "--resync", "--", ...parts], {
    cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit",
  });
  process.once("SIGINT", () => child.kill("SIGINT"));
  process.once("SIGTERM", () => child.kill("SIGTERM"));
  process.exitCode = await child.exited;
}
