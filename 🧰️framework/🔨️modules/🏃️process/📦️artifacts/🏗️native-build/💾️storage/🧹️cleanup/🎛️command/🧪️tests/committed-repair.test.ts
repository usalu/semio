import { expect, test } from "bun:test";
import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import ts from "typescript";
import * as leases from "../../../../../../🔒️leases/🟦️.ts";
import * as routing from "../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";

test("committed child repair retains parent mapping and exact exclusive writer, checked by the real leases and the real accepted cleanup", async () => {
  const source = ts.createSourceFile("command.ts", readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
  const declaration = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "withPersistentNativeCommittedChildRepairV1");
  expect(declaration).toBeDefined();
  const script = ts.transpileModule(declaration!.getText(source).replace(/^export /u, "") + "\nreturn withPersistentNativeCommittedChildRepairV1;", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const leaseDirectory = join(realpathSync(mkdtempSync(join(tmpdir(), "committed-repair-"))), "leases");
  const bodyFailure = Error("repair failed"), releaseFailure = Error("release failed");
  const run = (mode: string) => routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({ version: 1, owner: "fixture:repair", maximumElapsedMilliseconds: 0 }, { fixture: "repair" }, Date.now()), async invocation => {
  const control = routing.createIssuedResourceControlV1(invocation, "fixture:repair", 0);
  const parent = { root: "/parent/m", maximumPhysicalBytes: 100 }, options = { directory: "/parent-child", leaseDirectory, filesystemBytes: 64, maximumPhysicalBytes: 65, control };
  const receiver = { image: parent, guardOwner: {}, stage: "ready", facts: { backing: { dev: 1, ino: 2, size: 3 }, root: { dev: 4 } }, options: { leaseDirectory, control } };
  let original: leases.ResourceLease | undefined, held = false, device = 7, allocation = "original"; const events: string[] = [];
  const ports = {
    persistentReceivers: new Set([receiver]), checkResourceLeaseControl() {}, requireIssuedResourceControlRefinementV1() {}, verifyPersistentFacts() {}, isDeepStrictEqual,
    withNativeImageBorrowerOperationV1: async (_owner: unknown, actual: unknown, body: (value: unknown) => Promise<unknown>) => body(actual),
    withNativeStorageMappingReadV1: async (_binding: unknown, body: (value: unknown) => Promise<unknown>) => { events.push("mapping"); return body(control); },
    withNativeStorageCommittedMountedChildReadV1: async (_parent: unknown, _directory: unknown, _lease: unknown, _control: unknown, body: (original: object, read: () => Promise<object>) => Promise<unknown>) => { events.push("journal"); const read = async () => ({ filesystemBytes: 64, maximumPhysicalBytes: 65, receipt: "receipt", allocation, device }); return body(await read(), read); },
    withAcceptedPhysicalCleanupV1: routing.withAcceptedPhysicalCleanupV1,
    acquireResourceLease: async (request: Parameters<typeof leases.acquireResourceLease>[0]) => { const lease = await leases.acquireResourceLease(request); held = true; events.push("writer"); original = lease; return new Proxy(lease, { get: (target, key) => key !== "release" ? Reflect.get(target, key) : () => { target.release(); held = false; events.push("release"); if (mode === "both") throw releaseFailure; } }); },
    captureResourceLeaseWriterProofV1: (_lease: unknown, directory: string, resource: string, phase: leases.ResourceLeaseControl) => leases.captureResourceLeaseWriterProofV1(original!, directory, resource, phase),
    resourceLeasePathV1: leases.resourceLeasePathV1, requireAcceptedPhysicalCleanupWriterProofV1: leases.requireAcceptedPhysicalCleanupWriterProofV1, requireResourceLeaseWriterProofV1: leases.requireResourceLeaseWriterProofV1,
    requireAcceptedPhysicalCleanupControlV1: routing.requireAcceptedPhysicalCleanupControlV1, readAcceptedPhysicalCleanupV1: routing.readAcceptedPhysicalCleanupV1,
  };
  const repair = new Function(...Object.keys(ports), script)(...Object.values(ports));
  await repair(parent, options, async (custody: { check(): void; recheck(): Promise<void> }) => { custody.check(); await custody.recheck(); if (mode === "lost") original!.release(); device = 8; events.push("repair"); if (mode === "both") throw bodyFailure; if (mode === "changed") allocation = "changed"; });
  expect(events).toEqual(["mapping", "journal", "writer", "repair", "release"]);
  expect(held).toBe(false);
  events.length = 0;
  expect(() => repair({}, options, async () => {})).toThrow("Actual ready mounted recovery parent required");
  expect(events).toEqual([]);
  });
  await run("success");
  await expect(run("lost")).rejects.toThrow("Exact live original writer proof required");
  await expect(run("changed")).rejects.toThrow("Original committed compiler child changed");
  let failure: unknown; try { await run("both"); } catch (error) { failure = error; }
  const leaves = (error: unknown): unknown[] => error instanceof AggregateError ? error.errors.flatMap(leaves) : [error];
  expect(leaves(failure)).toContain(bodyFailure); expect(leaves(failure)).toContain(releaseFailure);
});
