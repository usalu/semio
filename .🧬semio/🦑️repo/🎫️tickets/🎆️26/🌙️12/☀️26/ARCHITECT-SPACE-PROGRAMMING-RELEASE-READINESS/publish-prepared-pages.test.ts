import { expect, test } from "bun:test";
import { join, resolve } from "node:path";
import { lstat, mkdir, mkdtemp, rm, writeFile, readFile } from "node:fs/promises";
import cases from "./publish-prepared-pages-cases.json" with { type: "json" };
import { createPreparationDirectoryV1, preparedPublicationSelectionV1, producerReceiptV1, requireFinishedV1 } from "./publish-prepared-pages.ts";
import { programmingPagesGeneratedV1 } from "./prepared-pages.ts";
import { optimizerOnlyProofSnapshotV1 } from "./browser-describe-receipt.ts";
import optimizerCases from "./optimizer-proof-cases.json" with { type: "json" };

const generated = resolve("ticket", "🗑️generated");
const directory = join(generated, "prepare-a");
const command = `repo tools exec --light repo -- ./📜️script.ts site programming prepare ${directory} --small-heap`;
const output = `Play standalone verified cohort ${"a".repeat(64)}\nPlay export complete: 1 families in ${directory}; rules in ${join(directory, "🔣️cdn.json")}\n`;
const id = "20261229T114811943Z-41139-796cxy";
test("only a successful terminal receipt can advance the serial handoff", () => {
  for (const row of cases) {
    const receipt = { command, state: row.state, exitCode: row.exitCode, id, firstFailure: row.firstFailure, terminator: row.terminator };
    if (row.valid) {
      expect(producerReceiptV1([{ id, receipt, output }], generated, directory)).toBe(id);
      expect(() => requireFinishedV1(receipt, value => value === command)).not.toThrow();
    } else {
      expect(() => producerReceiptV1([{ id, receipt, output }], generated, directory)).toThrow();
      const detail = row.firstFailure ? `failed in ${row.firstFailure.task}: ${row.firstFailure.line}` : row.diagnostic;
      expect(() => requireFinishedV1(receipt, value => value === command)).toThrow(detail ? `${id} ${detail}` : undefined);
    }
  }
});
test("producer identity must be exact and unique", () => {
  const receipt = { command, state: "finished", exitCode: 0 };
  expect(() => producerReceiptV1([], generated, directory)).toThrow();
  expect(() => producerReceiptV1([{ id, receipt: { ...receipt, command: command + " extra" }, output }], generated, directory)).toThrow();
  expect(() => producerReceiptV1([{ id, receipt, output }, { id, receipt, output }], generated, directory)).toThrow();
  expect(() => producerReceiptV1([{ id: "bad", receipt, output }], generated, directory)).toThrow();
  expect(() => producerReceiptV1([{ id, receipt, output }], generated, directory + "-other")).toThrow();
});
test("a truncated managed command binds to the exact export evidence", () => {
  const longDirectory = join(generated, "x".repeat(100));
  const longCommand = `repo tools exec --light repo -- ./📜️script.ts site programming prepare ${longDirectory} --small-heap`;
  const longOutput = `Play standalone verified cohort ${"a".repeat(64)}\nPlay export complete: 1 families in ${longDirectory}; rules in ${join(longDirectory, "🔣️cdn.json")}\n`;
  const receipt = { command: Buffer.from(longCommand).subarray(0, 200).toString("utf8"), state: "finished", exitCode: 0 };
  const short = { ...receipt, command: longCommand.slice(0, 160) };
  expect(() => producerReceiptV1([{ id, receipt: short, output: longOutput }], generated, longDirectory)).toThrow();
  expect(producerReceiptV1([{ id, receipt, output: longOutput }], generated, longDirectory)).toBe(id);
  expect(() => producerReceiptV1([{ id, receipt, output: longOutput }], generated, longDirectory + "x")).toThrow();
});

test("a wrapped launcher record can end inside a UTF-8 code point", () => {
  const wrapper = "repo capacity run --memory=3584 --cpu=2 --jobs=1 -- ";
  const prefix = wrapper + "repo tools exec --light repo -- ./📜️script.ts site programming prepare ";
  const base = join(generated, "prepare-");
  const padding = "x".repeat(198 - Buffer.byteLength(prefix + base));
  const splitDirectory = base + padding + "🧬-rest";
  const splitOutput = `Play standalone verified cohort ${"a".repeat(64)}\nPlay export complete: 1 families in ${splitDirectory}; rules in ${join(splitDirectory, "🔣️cdn.json")}\n`;
  const displayed = prefix + base + padding + "��";
  const receipt = { command: displayed, state: "finished", exitCode: 0 };
  expect(producerReceiptV1([{ id, receipt, output: splitOutput }], generated, splitDirectory)).toBe(id);
  expect(producerReceiptV1([{ id, receipt: { ...receipt, command: displayed.slice(0, -2) }, output: splitOutput }], generated, splitDirectory)).toBe(id);
  expect(() => producerReceiptV1([{ id, receipt: { ...receipt, command: displayed.slice(0, -1) }, output: splitOutput }], generated, splitDirectory)).toThrow();
});

test("preparation uses short exclusive directories without replacing previous exports", async () => {
  const parent = join(import.meta.dir, "🗑️generated");
  await mkdir(parent, { recursive: true });
  const sandbox = await mkdtemp(join(parent, "pp-"));
  try {
    const saved = join(sandbox, "p0");
    await mkdir(saved);
    const witness = join(saved, "receipt.json");
    await writeFile(witness, "{}");
    const produced = await Promise.all([createPreparationDirectoryV1(sandbox), createPreparationDirectoryV1(sandbox)]);
    expect(produced.sort()).toEqual([join(sandbox, "p1", "e"), join(sandbox, "p2", "e")]);
    for (const candidate of produced) {
      await expect(lstat(candidate)).rejects.toMatchObject({ code: "ENOENT" });
      await expect(lstat(candidate + ".partial")).rejects.toMatchObject({ code: "ENOENT" });
    }
    expect(await readFile(witness, "utf8")).toBe("{}");
  } finally {
    await rm(sandbox, { recursive: true, force: true });
  }
});

test("the Programming staging ticket fits the longest retained export member", async () => {
  const relativeMember = "play/🖼️assets/🌱️metabolism/🎨️representation/🔋️cylindric-tambours/🏠️single-storey/💥️cylindric-tambour_single-storey_collider.glb";
  const ticket = JSON.parse(await readFile(join(programmingPagesGeneratedV1, "..", "🎫️ticket.json"), "utf8"));
  expect(ticket.goal).toBe("ARCHITECT");
  expect(join(programmingPagesGeneratedV1, "p1", "e.partial", relativeMember).length).toBeLessThanOrEqual(256);
});

test("the optimized publication gate is the default and proof requires an explicit selection", () => {
  expect(preparedPublicationSelectionV1([id])).toEqual({ describe: id, gate: "production" });
  expect(preparedPublicationSelectionV1([id, "production"])).toEqual({ describe: id, gate: "production" });
  expect(preparedPublicationSelectionV1([id, "proof"])).toEqual({ describe: id, gate: "proof" });
  expect(preparedPublicationSelectionV1([id, "proof-then-production"])).toEqual({ describe: id, gate: "proof-then-production" });
  expect(() => preparedPublicationSelectionV1([id, "proof", "production"])).toThrow();
  expect(() => preparedPublicationSelectionV1(["bad", "proof"])).toThrow();
});


test("the optimized run may retry the same sealed source only for a byte limit refusal", () => {
  const snapshot = "/tmp/c/" + "a".repeat(12);
  for (const row of optimizerCases) {
    const detail = `WebAssembly core of ${row.size} bytes and ${row.functions} functions exceeds 1000000 functions or the optimizer bound of 268435456 bytes; shrink the component`;
    const receipt = {
      command: "repo tools exec --light repo -- dev browser-describe architect",
      state: "failed",
      exitCode: row.exitCode,
      firstFailure: { line: row.omit === "diagnostic" ? "error[E0308]: mismatched types" : `error: ${detail}` },
    };
    const source = `[snapshot] source root ${snapshot} digest ${(row.omit === "digest" ? "b" : "a").repeat(64)}`;
    const transpiler = `[native-build] semio-hub-${row.omit === "component" ? "other" : "architect"}-component transpile: ${detail}`;
    const output = [row.omit === "source" ? "" : source, row.omit === "transpiler" ? "" : transpiler].join("\n");
    const witness = row.allowed ? { root: snapshot, digest: "a".repeat(64) } : undefined;
    expect(optimizerOnlyProofSnapshotV1(receipt, output), row.label).toEqual(witness);
    if (row.allowed) {
      expect(optimizerOnlyProofSnapshotV1(receipt, output + "\n" + source)).toBeUndefined();
      const other = { ...receipt, command: receipt.command + " --snapshot-root=/tmp/c/bbbbbbbbbbbb" };
      expect(optimizerOnlyProofSnapshotV1(other, output)).toBeUndefined();
    }
  }
});
