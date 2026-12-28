/** 🧪️ Contract: every run of the holder census gives the frozen answer, the independent answer and a schema-valid one; a real census is bounded and no census passes `-w`.
 * @see ./🔣️.json */
import { expect, test } from "bun:test";
import { chmodSync, closeSync, mkdtempSync, openSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import vectors from "./🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { askHoldersSyncV1, askHoldersV1, holderAskedQuestionV1, judgeHolderListingV1, holderNameV1, readProcPathsV1, holderCensusCommandV1, holderUnknownTextV1, judgeHolderCensusV1, type HolderQuestionV1, type HolderListingNameV1, type HolderRunV1 } from "../🟦️.ts";

const cases = vectors.cases as unknown as { name: string; question: HolderQuestionV1; run: HolderRunV1; answer: unknown; ignore?: string[]; unresolved?: string[] }[];
const scratch = () => realpathSync(mkdtempSync(join(tmpdir(), "semio-holders-")));

test("every case equals the frozen answer, the independent answer and the schema", () => {
  const oracle = Bun.spawnSync(["python3", "-I", join(import.meta.dirname, "🐍️.py")], { stdin: readFileSync(join(import.meta.dirname, "🔣️.json")) });
  expect(oracle.exitCode, oracle.stderr.toString()).toBe(0);
  expect(JSON.parse(oracle.stdout.toString())).toEqual({ answers: cases.map(row => row.answer), asked: vectors.asked.map(row => row.asked), listings: vectors.listings.map(row => ({ listed: row.listed, covers: row.covers })), proc: vectors.proc.map(row => row.paths), names: vectors.names.map(row => row.name) });
  expect(vectors.names.map(row => holderNameV1(row.escaped))).toEqual(vectors.names.map(row => row.name));
  for (const row of vectors.listings) {
    const listing = judgeHolderListingV1(row.listing as HolderListingNameV1, row.run as HolderRunV1, path => path);
    expect([listing.kind === "listed", listing.kind === "listed" && listing.covers(row.paths)], row.name).toEqual([row.listed, row.covers]);
  }
  for (const row of vectors.proc) {
    const processes = row.processes as unknown as Record<string, { owner: number; error?: string; cwd?: string; descriptors?: string[]; maps?: string }>;
    const read = (pid: string) => { const found = processes[pid]!; if (found.error) throw Object.assign(Error(found.error), { code: found.error }); return found; };
    const answer = readProcPathsV1({ uid: row.uid, names: () => Object.keys(processes), owner: pid => processes[pid]!.owner, cwd: pid => read(pid).cwd!, descriptors: pid => read(pid).descriptors!, maps: pid => read(pid).maps! });
    expect(answer.kind === "listed" ? answer.paths.map(entry => [entry.pid, entry.descriptor, entry.path]) : null, row.name).toEqual(row.paths);
  }
  for (const row of vectors.asked) expect(holderAskedQuestionV1(row.question as HolderQuestionV1, path => row.exists.includes(path)), row.name).toEqual(row.asked as HolderQuestionV1);
  const valid = new Ajv({ strict: false }).compile(schema.definitions.Answer);
  for (const row of cases) {
    const answer = judgeHolderCensusV1(row.run, row.question, holder => row.ignore?.includes(holder.command) ?? false, path => row.unresolved?.includes(path) ? undefined : path);
    expect(answer, row.name).toEqual(row.answer as never);
    expect(valid(answer), row.name).toBe(true);
  }
});

test("no census command passes -w: it would also silence the warning about the asked mount, and an unreadable one would read as free", () => {
  for (const args of Object.values(schema.definitions.Policy.const.arguments)) expect(args).not.toContain("-w");
  expect(holderCensusCommandV1({ of: "paths", paths: ["/x"] }, "win32")).toBeUndefined();
});

test.skipIf(process.platform === "win32")("a census that hangs or is missing answers unknown within its own limit and says why in both languages", async () => {
  const root = scratch();
  try {
    const hangs = join(root, "hangs");
    writeFileSync(hangs, "#!/bin/sh\nexec sleep 30\n");
    chmodSync(hangs, 0o755);
    const question: HolderQuestionV1 = { of: "paths", paths: [hangs] }, command = { ...holderCensusCommandV1(question)!, program: hangs, milliseconds: 500 };
    for (const answer of [askHoldersSyncV1(question, undefined, command), await askHoldersV1(question, { command })]) {
      expect(answer).toMatchObject({ kind: "unknown", reason: "timeout" });
      if (answer.kind !== "unknown") continue;
      expect(holderUnknownTextV1(answer, question)).toContain("were not answered");
      expect(holderUnknownTextV1(answer, question)).toContain("wurden nicht");
    }
    expect(askHoldersSyncV1(question, undefined, { ...command, program: join(root, "absent") })).toMatchObject({ kind: "unknown", reason: "no-program" });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test.skipIf(process.platform === "win32" || !Bun.which("lsof"))("the real census finds this process holding its own open file and calls a closed one free", async () => {
  const root = scratch();
  try {
    const held = join(root, "held"), closed = join(root, "closed");
    writeFileSync(closed, "");
    const descriptor = openSync(held, "w");
    try {
      const answer = await askHoldersV1({ of: "paths", paths: [held] });
      expect(answer.kind).toBe("held");
      if (answer.kind === "held") expect(answer.holders.map(holder => holder.pid)).toContain(process.pid);
    } finally {
      closeSync(descriptor);
    }
    expect(askHoldersSyncV1({ of: "paths", paths: [closed] })).toEqual({ kind: "free" });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("an empty listing of the whole machine is unknown, an empty listing of one port found nothing", () => {
  const run = { status: 1, stdout: "", stderr: "" };
  for (const name of ["open", "descriptors", "working-directories"] as const) expect(judgeHolderListingV1(name, run).kind, name).toBe("unknown");
  expect(judgeHolderListingV1("listeners", run).kind).toBe("listed");
});
