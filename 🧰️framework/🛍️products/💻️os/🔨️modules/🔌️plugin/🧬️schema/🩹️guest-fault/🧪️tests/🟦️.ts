/** 🩹️ Guest panic faults on the browser side: Ajv admits every vector fault as a framework `Fault` and as a `GuestPanicFaultV1`,
 * `guestFaultError` reads each vector back with its export, event and location, and the generated host shim's `report-fault`
 * throws that typed error and keeps it for the bridge, so the call ends at once. */
import Ajv from "ajv";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, test } from "bun:test";
import diagnostic from "../../../../../../../🔨️modules/⚠️diagnostic/🧬️schema/🎛️controlled/🔣️.json" with { type: "json" };
import schema from "../🔣️.json" with { type: "json" };
import vectors from "./🔣️.json" with { type: "json" };
import { guestFaultError } from "../🟦️.ts";
import { isGuestTrapV1 } from "../../../🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🪤️guest-trap/🟦️.ts";
import { hostShimSource } from "../../../🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";

const ajv = new Ajv({ strict: false, allErrors: true });
ajv.addSchema(diagnostic);
const validate = ajv.compile(schema);
const encoded = (fault: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify({ severity: "error", scope: {}, retainedProgress: { copiedItems: 0, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 }, ...(fault as object) }));

describe("guest panic fault", () => {
  for (const row of vectors.cases) test(`${row.name}: the schema admits it and the error names it`, () => {
    const wire = JSON.parse(new TextDecoder().decode(encoded(row.fault)));
    expect(validate(wire), JSON.stringify(validate.errors)).toBe(true);
    const error = guestFaultError(encoded(row.fault));
    expect(error.fault).toEqual(wire);
    expect(error.message.startsWith(`plugin.guest-panic: ${row.message} (${row.fault.params.export}`)).toBe(true);
    if (row.event) expect(error.message).toContain(`handling ${row.event}`);
    if (row.location) expect(error.message).toContain(`at ${row.location.file}:${row.location.line}:${row.location.column}`);
  });

  test("a fault of another code or a missing export is refused by the schema", () => {
    expect(validate(JSON.parse(new TextDecoder().decode(encoded({ ...vectors.cases[0]!.fault, code: "plugin.internal" }))))).toBe(false);
    expect(validate(JSON.parse(new TextDecoder().decode(encoded({ ...vectors.cases[0]!.fault, params: { event: "timer" } }))))).toBe(false);
  });

  test("a guest panic counts as a trap, a fault the guest reports otherwise does not", () => {
    expect(isGuestTrapV1(guestFaultError(encoded(vectors.cases[0]!.fault)))).toBe(true);
    expect(isGuestTrapV1(guestFaultError(encoded({ ...vectors.cases[0]!.fault, code: "plugin.internal" })))).toBe(false);
  });

  test("unreadable bytes still end the call with a typed guest panic", () => {
    expect(guestFaultError(new Uint8Array([0xff, 0x00])).fault.code).toBe("plugin.guest-panic");
  });

  test("the generated host shim throws the typed fault from report-fault and keeps it for the bridge", async () => {
    const directory = mkdtempSync(join(tmpdir(), "guest-fault-shim-"));
    try {
      const file = join(directory, "shim.mjs");
      writeFileSync(file, hostShimSource());
      const { createActorHost } = await import(pathToFileURL(file).href);
      const host = createActorHost("fem#1", 1n);
      expect(host.__guestFault()).toBeUndefined();
      let thrown: unknown;
      try { host.reportFault(encoded(vectors.cases[0]!.fault)); } catch (error) { thrown = error; }
      expect((thrown as { fault: { code: string; params: Record<string, string> } }).fault.params).toEqual(vectors.cases[0]!.fault.params as Record<string, string>);
      expect(host.__guestFault()).toBe(thrown);
    } finally { rmSync(directory, { recursive: true, force: true }); }
  });
});
