/** 📸️ Checks copied-file hashing under the existing managed request, with a different ambient envelope. */
import { expect, mock, test } from "bun:test";
import { createHash } from "node:crypto";
import { appendFile, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import fixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧮️digest/📁️files/🧪️tests/content.json" with { type: "json" };
import inventory from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📋️inventory/🔣️.json" with { type: "json" };
import transport from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/../📥️source/🔬️observation/🔣️.json" with { type: "json" };
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔣️.json" with { type: "json" };
import { snapshotRefreshV1, snapshotRefresherSetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/📌️read/🟦️.ts";
import { snapshotAcquireV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts";
import { snapshotRunV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts";
import { storeGateV1 } from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {
  createScriptProcessEnvelope, readScriptPolicy, scriptProcessEnvironment, scriptInvocationEnvironment,
  SCRIPT_PROCESS_INVOCATION_ENV, withScriptProcessEnvelope, type ScriptInvocation,
} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const native = pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/../📥️source/🔬️observation/🟦️.ts")).href;
const source = pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧮️digest/📁️files/🟦️.ts")).href;
const envelope = (owner: string) => createScriptProcessEnvelope(readScriptPolicy({ version: 1, owner, maximumElapsedMilliseconds: 60_000 }), {}, Date.now());
const workerFlag = transport.definitions.Worker.const.environment;
const executableFlag = inventory.definitions.Protocol.const.environment;

const issuedReaders: ScriptInvocation[] = [];
mock.module(native, () => ({
  createNativeSourceFileReaderV1: (_executable: string, original: ScriptInvocation) => {
    issuedReaders.push(original);
    return async () => undefined;
  },
}));
const { snapshotFillHashesV1 } = await import(source);

test("copied-file hashes use the admitted request environment", async () => {
  const start = issuedReaders.length;
  const old = Object.fromEntries([SCRIPT_PROCESS_INVOCATION_ENV, workerFlag, executableFlag].map(key => [key, process.env[key]]));
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "sh-"));
  const worker = { [workerFlag]: "1", [executableFlag]: process.execPath };
  try {
    const ambient = scriptProcessEnvironment(envelope("fixture:ambient"), worker);
    for (const [key, value] of Object.entries(ambient)) if (value !== undefined) process.env[key] = value;
    const entries: Record<string, [string, string | null]> = {};
    for (const [name, content] of Object.entries(fixture.files)) {
      await writeFile(join(dir, name), content);
      entries[name] = ["0:0:0:-:", null];
    }
    await withScriptProcessEnvelope(envelope("fixture:refresh"), async active => {
      const receipt = join(dir, "refresh.receipt.json");
      const owned = scriptInvocationEnvironment(active, { ...worker, [policy.environment.receipt]: receipt });
      const signal = new AbortController().signal;
      const replacement = { digest: "sha256:" + "1".repeat(64), root: dir };
      snapshotRefresherSetV1(receipt, async (environment, receivedSignal) => {
        expect(environment).toBe(owned);
        expect(receivedSignal).toBe(signal);
        await snapshotFillHashesV1(dir, dir, entries, Object.keys(entries), receivedSignal, undefined, environment);
        return replacement;
      });
      try {
        expect(await snapshotRefreshV1(owned, signal)).toEqual(replacement);
      } finally {
        snapshotRefresherSetV1(receipt, undefined);
      }
      expect(issuedReaders.slice(start)).toEqual([active]);
      for (const [name, content] of Object.entries(fixture.files)) {
        expect(entries[name]?.[1]).toBe(createHash("sha256").update(content).digest("hex"));
      }
    });
    await expect(withScriptProcessEnvelope(envelope("fixture:unrelated"), async () => {
      await snapshotFillHashesV1(dir, dir, entries, Object.keys(entries), undefined, undefined, ambient);
    })).rejects.toThrow("Nested Original process envelope must preserve its actual parent");
  } finally {
    for (const [key, value] of Object.entries(old)) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
    await rm(dir, { recursive: true, force: true });
  }
});


test("the production refresher keeps the original lane and publishes the replacement under the planning request", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "sr-"));
  const root = join(dir, "live");
  const sourcePath = "🧰️framework/a/example.ts";
  const base = join(dir, "base");
  const store = join(dir, "store");
  const segment = join(store, "v1", "origins", "g1-test", "segments", "000000000001.jsonl");
  const notices: string[] = [];
  const supplied = { base, store, heavyMembers: [], link: async () => {}, sleep: async () => {}, notice: (message: string) => notices.push(message) };
  const write = async (value: string, tick: number) => {
    await writeFile(join(root, sourcePath), value);
    await appendFile(segment, JSON.stringify({
      version: 1, hlc: `${tick}-000000-g1-test`, operation: "put", path: sourcePath,
      sha256: createHash("sha256").update(value).digest("hex"), bytes: Buffer.byteLength(value), executable: false,
    }) + "\n");
  };
  const oldWire = process.env[SCRIPT_PROCESS_INVOCATION_ENV];
  try {
    await mkdir(join(root, "🧰️framework", "a"), { recursive: true });
    await mkdir(store, { recursive: true });
    await storeGateV1.settle(store);
    await mkdir(resolve(segment, ".."), { recursive: true });
    await writeFile(join(root, "package.json"), "{}\n");
    await write("export const version = 1;\n", 1);
    const seed = await snapshotAcquireV1({ root, lane: "seed", mode: "root", base, build: true }, supplied);
    expect(seed?.consistent).toBe(true);
    const initial: NodeJS.ProcessEnv = { SEMIO_LANGUAGE: "en" };
    const plan = await snapshotRunV1({ root, cwd: root, operation: ["run", "demo:dev"], mode: "digest",
      entry: join(root, "repo.mjs"), arguments: [], environment: initial, lane: "initial",
    }, supplied);
    if (plan.kind !== "inline" || !plan.receipt || !plan.finish) throw new Error("Missing leased source lane: " + notices.slice(-4).join(" | "));
    try {
      const first = plan.receipt;
      await write("export const version = 2;\n", Date.now());
      const ambient = scriptProcessEnvironment(envelope("fixture:ambient-refresh"), {});
      process.env[SCRIPT_PROCESS_INVOCATION_ENV] = ambient[SCRIPT_PROCESS_INVOCATION_ENV];
      const retired = await withScriptProcessEnvelope(envelope("fixture:planner"), async owner => {
        const requested = { ...initial, [workerFlag]: "1", [executableFlag]: process.execPath };
        expect(requested[SCRIPT_PROCESS_INVOCATION_ENV]).toBeUndefined();
        const refreshed = await snapshotRefreshV1(requested, undefined, owner);
        expect(requested[SCRIPT_PROCESS_INVOCATION_ENV]).toBeUndefined();
        if (!refreshed) throw new Error("Missing replacement");
        expect(issuedReaders).toContain(owner);
        expect(refreshed.digest).not.toBe(first.digest);
        expect(await readFile(join(first.snapshotRoot, sourcePath), "utf8")).toContain("version = 1");
        expect(await readFile(join(refreshed.root, sourcePath), "utf8")).toContain("version = 2");
        return refreshed.root;
      });
      expect(retired).not.toBe(first.snapshotRoot);
    } finally { await plan.finish(); }
  } finally {
    if (oldWire === undefined) delete process.env[SCRIPT_PROCESS_INVOCATION_ENV];
    else process.env[SCRIPT_PROCESS_INVOCATION_ENV] = oldWire;
    await rm(dir, { recursive: true, force: true });
  }
});

test("refresh cannot replace a foreign supplied envelope with the injected original", async () => {
  const { withSnapshotSourceFileReaderV1 } = await import(source);
  const receipt = join(import.meta.dir, "unused-foreign.receipt.json");
  const environment = scriptProcessEnvironment(envelope("fixture:foreign"), {
    [workerFlag]: "1",
    [executableFlag]: process.execPath,
    [policy.environment.receipt]: receipt,
  });
  const result = { digest: "sha256:" + "2".repeat(64), root: import.meta.dir };
  const reached = issuedReaders.length;
  snapshotRefresherSetV1(receipt, input =>
    withSnapshotSourceFileReaderV1(input, "snapshot:copied-files", async () => result));
  try {
    await expect(withScriptProcessEnvelope(envelope("fixture:owning-root"), original =>
      snapshotRefreshV1(environment, undefined, original))).rejects.toThrow("Nested Original process envelope must preserve its actual parent");
    expect(issuedReaders).toHaveLength(reached);
  } finally {
    snapshotRefresherSetV1(receipt, undefined);
  }
});
