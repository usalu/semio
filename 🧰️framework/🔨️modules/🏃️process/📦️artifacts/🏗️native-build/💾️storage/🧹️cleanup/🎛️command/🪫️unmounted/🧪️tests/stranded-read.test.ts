import { expect, test } from "bun:test";
import Ajv from "ajv";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { readFileSync } from "node:fs";
import ts from "typescript";
import { testPythonV1 } from "../../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./stranded-read.json" with { type: "json" };
import { isNativeExistingStrandedReadV1 } from "../🟦️.ts";

test("reserved remounting recognizes only exact unmounted inventory", () => {
  const validate = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/StrandedReadCase" });
  for (const row of cases) expect(validate(row), row.name).toBe(true);
  const actual = cases.map(row => isNativeExistingStrandedReadV1(row));
  expect(actual).toEqual(cases.map(row => row.expected));
  const python = testPythonV1();
  if (!python) throw new Error("Python required for the independent oracle");
  const result = spawnSync(python, ["-I", join(import.meta.dir, "stranded-read.py"), join(import.meta.dir, "stranded-read.json")], { encoding: "utf8" });
  expect(result.status, result.stderr).toBe(0);
  expect(JSON.parse(result.stdout)).toEqual(actual);
});

test("shared observation stays read-only and the writer rechecks before recovery", async () => {
  const source = ts.createSourceFile("command.ts", readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
  const inspect = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "inspectPersistentReceiver");
  expect(inspect).toBeDefined();
  const script = ts.transpileModule(inspect!.getText(source) + "\nreturn inspectPersistentReceiver;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const sample = cases[0]!, directory = "/safe", image = sample.image, root = "/safe/m", stat = (dev: number, ino: number, size = 0) => ({ dev, ino, size, mode: 0, nlink: 1, isDirectory: () => true, isFile: () => true, isSymbolicLink: () => false });
  const folder = stat(1, 10), backing = stat(1, 12, 20), record = { stamp: "receipt", bytes: Buffer.from(JSON.stringify({ filesystemBytes: 64, maximumPhysicalBytes: 64, ino: 12, size: 20, dev: "1", mountDirectory: {}, ancestry: {} })) };
  for (const [mode, stage, expected, effects, mountDevice, stray, mountedScratch] of [["remounting", "reserved", "inactive", 0, 1, undefined, false], ["mounted", "reserved", "refuse", 0, 1, undefined, false], ["remounting", "writer", "inactive", 1, 1, undefined, false], ["remounting", "reserved", "refuse", 0, 2, undefined, false], ["remounting", "reserved", "refuse", 0, 1, "unexpected", false], ["remounting", "reserved", "refuse", 0, 2, undefined, true]] as const) {
    let recoveries = 0, heals = 0;
    const ports = {
      checkResourceLeaseControl() {}, readNativeBootSessionV1: async () => {}, healNativeProcessBootV1: async () => { heals++; }, exact() {}, nativeRecomputableRetirementPendingV1: () => false,
      existsSync: () => true, nativePartitionPublicationPendingV1: () => false, requireNativeImagePublicationSettledV1() {}, join, nativeImageRootV1: () => root,
      observeNativeReceiverPairV1: () => ({ folder, backing, mount: stat(mountDevice, 13), record }), receiverSchema: { definitions: { Protocol: { const: { maximumReceiptBytes: 4096, maximumOpeningObservations: 10 } } } },
      imageSchema: { definitions: { ImageReceipt: {} } }, mountDirectorySchema: {}, validateJsonSchemaSubset: () => [], nativeImageBackingAllocatedBytesV1: () => 0,
      readPublishedNativeFundedStageReceiptV1: async () => undefined, readNativeImageAncestryV1: () => ({}), requireNativeImageAncestryBindingV1() {}, bindPublishedNativeImageMountDirectoryV1: () => ({}),
      observeSharedNativeImageInventoryV1: async (_run: unknown, select: (value: unknown) => unknown) => select({ images: mountedScratch ? [{ "image-path": image, "system-entities": sample.images[0]!["system-entities"].map(entry => entry["dev-entry"] === "/dev/disk7s2" ? { ...entry, "mount-point": root } : entry) }] : sample.images }), limits: { maximumObservedImages: 20, maximumObservedEntities: sample.maximumEntities },
      inventoryPolicy: () => ({}), readNativeImageRetirementFileV1: () => record, stampFrom: (value: unknown) => value, isNativeExistingStrandedReadV1,
      observePersistentOwnedApfsV1: async () => ({ state: "scratch-mounted" }),
      recoverNativeImageStrandedV1: async () => { recoveries++; return { device: "/dev/disk6", mountPoints: [] }; }, invalidateNativeImageRosterV1() {}, requireNativeImageMountDirectoryV1() {}, firstEntry: () => stray,
      statfsSync: () => ({ blocks: 1, bsize: 1 }),
    };
    const observe = new Function(...Object.keys(ports), script)(...Object.values(ports));
    const receiver = { options: { directory, leaseDirectory: "/leases", filesystemBytes: 64, maximumPhysicalBytes: 64 }, existingOnly: mode, stage, parents: new Map(), observations: 0 };
    if (mountedScratch) await expect(observe(receiver, {})).rejects.toThrow("Owned Native primary volume required at canonical root");
    else if (expected === "refuse") await expect(observe(receiver, {})).rejects.toThrow();
    else expect(await observe(receiver, {})).toBe(expected);
    expect(recoveries).toBe(effects);
    expect(heals).toBe(stage === "writer" ? 1 : 0);
  }
});
