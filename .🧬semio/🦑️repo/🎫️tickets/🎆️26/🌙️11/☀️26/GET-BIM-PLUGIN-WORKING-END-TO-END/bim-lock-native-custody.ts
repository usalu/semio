import assert from "node:assert/strict";
import { closeSync, fstatSync, openSync, readFileSync, readSync } from "node:fs";
import { join } from "node:path";

const resolverId = "20261230T160755434Z-88724-v4z5k0";
const readbackPin = "914d8e83be51730d5b8a409d4d6e7bff963ceea321132628bf735393352f6b0d";
type Run = Readonly<{
  id: string; pid: number; version: number; state: string; exitCode: number;
  command: string; startedAtMs: number; finishedAtMs: number; result: readonly string[];
}>;
type Plan = Readonly<{
  schema: string; resolveId: string; planPin: string; sourceCut: string; anchorPin: string;
  affected: number; total: number; locks: Readonly<{ regenerate: readonly string[]; remove: readonly string[] }>;
}>;
type Input = Readonly<{
  id: string; planPin: string; sourceCut: string; anchorPin: string; input: string; output: string;
  paths: readonly string[]; entries: readonly Readonly<{ path: string; op: string }>[];
}>;
const validLock = (path: string) => typeof path === "string" && !/[\\:\u0000-\u001f]/u.test(path) &&
  path.split("/").every(part => part && part !== "." && part !== "..") &&
  (path === "Cargo.lock" || path.endsWith("/Cargo.lock"));

/** 🧾 Correlates terminal native success, its published slice paths, and its reviewed workspace plan. */
export function assertBimNativeLockCustodyV1(request: Input & {run: Run; plan: Plan; publication: string}) {
  const { run, plan, id, planPin, sourceCut, anchorPin, input, output, paths, entries } = request;
  assert.ok(run?.version === 1 && run.id === id && Number.isSafeInteger(run.pid) &&
    id.split("-")[1] === String(run.pid) && run.state === "finished" && run.exitCode === 0 &&
    Number.isSafeInteger(run.startedAtMs) && Number.isSafeInteger(run.finishedAtMs) && run.finishedAtMs >= run.startedAtMs &&
    typeof run.command === "string" && run.command.includes("bim-frozen-lock.ts " + input + " " + output + " " + planPin.slice(0,12)),
    "The exact native BIM resolver has not finished successfully");
  const result = run.result?.at(-1);
  assert.ok(typeof result === "string" && result.length > 0 && request.publication.startsWith(result),
    "Native BIM resolver record and full lock result differ");
  const publication = JSON.parse(request.publication);
  assert.ok(publication?.version === 1 && publication.command === "lock" && publication.status === "passed" &&
    paths.length > 0 && publication.stage === paths[0], "Native BIM resolver published a different lock stage");
  assert.deepEqual(publication.stages ?? [publication.stage], paths, "Native BIM resolver published a different lock slice group");

  assert.ok(plan?.schema === "semio.bim.native-lock-plan-readback/v1" && plan.resolveId === id && plan.planPin === planPin &&
    plan.sourceCut === sourceCut && plan.anchorPin === anchorPin && Number.isSafeInteger(plan.total) &&
    Array.isArray(plan.locks?.regenerate) && Array.isArray(plan.locks?.remove) &&
    plan.affected === plan.locks.regenerate.length + plan.locks.remove.length && plan.affected <= plan.total,
    "The reviewed native workspace plan differs from this release");
  const expected = new Map([
    ...plan.locks.regenerate.map(path => [path, "write"] as const),
    ...plan.locks.remove.map(path => [path, "delete"] as const),
  ]);
  assert.ok(expected.size === plan.affected && [...expected.keys()].every(validLock), "Invalid native workspace lock inventory");
  const seen = new Set<string>();
  for (const { path, op } of entries) {
    assert.ok(!seen.has(path) && expected.get(path) === op, "Native lock lies outside its planned workspace or operation: " + path);
    seen.add(path);
  }
  return { id, pid: run.pid, affected: plan.affected, unchanged: plan.affected - seen.size };
}

/** 📂 Reads the issued native record and the pinned readback for the frozen BIM release. */
export function readBimNativeLockCustodyV1(workspace: string, generated: string, input: Omit<Input,"id">) {
  const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
  const reviewed = readFileSync(join(generated,"bim-native-lock-plan-readback-1744.json"));
  assert.equal(sha(reviewed), readbackPin, "Reviewed native workspace plan changed");
  const directory = join(workspace,".cache","f","runs",resolverId);
  const terminal = readFileSync(join(directory,"run.json"));
  const output = openSync(join(directory,"output.log"), "r");
  let publication: string;
  try {
    const file = fstatSync(output);
    assert.ok(file.isFile() && file.size > 0, "Invalid native resolver output log");
    const tail = Buffer.alloc(Math.min(file.size, 65536));
    assert.equal(readSync(output, tail, 0, tail.length, file.size - tail.length), tail.length, "Native resolver log was incomplete");
    const text = tail.toString("utf8").trimEnd();
    const separator = text.lastIndexOf("\n");
    assert.ok(separator >= 0 || file.size === tail.length, "Native resolver final record exceeds its readback bound");
    publication = text.slice(separator + 1);
  } finally { closeSync(output); }
  const summary = assertBimNativeLockCustodyV1({
    ...input, id: resolverId, run: JSON.parse(terminal.toString("utf8")), plan: JSON.parse(reviewed.toString("utf8")), publication,
  });
  return { ...summary, readbackPin, terminalPin: sha(terminal), publicationPin: sha(Buffer.from(publication)) };
}
