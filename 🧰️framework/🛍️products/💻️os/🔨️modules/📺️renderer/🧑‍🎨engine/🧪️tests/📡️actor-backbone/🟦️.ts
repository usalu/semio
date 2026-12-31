import Ajv from "ajv";
import deepEqual from "fast-deep-equal";
import { describe, expect, it } from "vitest";

import fixture from "../../🧱️elements/🔌️PluginRuntime/📡️backbone/🧪️tests/🧫️fixtures/🔣️.json";
import { ActorDocumentBindingV1, ActorDocumentMessagePortV1, decodeDocumentBackboneControlV1, documentBackboneEffectV1, encodeDocumentBackboneControlV1, requireDocumentBackboneReceiptV1 } from "@semio-tech/framework/backbone/binding";
import { decodeBackboneMessage, encodeBackboneMessage, encodePackValue, packUInt, type BinaryBackboneMessage } from "@semio-tech/framework-os";
import bindingSchema from "@semio-tech/framework-plugin/backbone/binding/schema.json";
import bindingFixture from "@semio-tech/framework-plugin/backbone/binding/testing/fixtures.json";
import rendererSchema from "../../../🧬️schema/🔣️.json";
import { FRAMEWORK_RESERVED_JOB_KIND } from "@semio-tech/framework";
import { createSpawnedJobDriver } from "../../🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts";

const owner = { ...fixture.owner, activationGeneration: BigInt(fixture.owner.activationGeneration) };
const source = { runtimeKey: owner.runtimeKey, clientInstanceId: owner.clientInstanceId, scope: owner.scope };
function comparable(value: unknown): unknown {
  if (value instanceof Uint8Array) return Array.from(value);
  if (Array.isArray(value)) return value.map(comparable);
  if (value !== null && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, comparable(item)]));
  return value;
}
function deferred() {
  let resolve!: () => void;
  const promise = new Promise<void>(done => { resolve = done; });
  return { promise, resolve };
}

describe("actor-owned document backbone", () => {
  it("keeps whole actor renderer trials outside canonical domain schema", () => {
    for (const name of ["ActorDocumentPortFixtureV1", "PluginRuntimeChannelCloseV1", "PluginRuntimeLifecycleSchedulerV1"]) expect(Object.hasOwn(rendererSchema.$defs,name)).toBe(false);
    const validate = new Ajv({strict:true}).addSchema(rendererSchema).getSchema(`${rendererSchema.$id}#/$defs/ActorDocumentPortOwnerV1`)!;
    expect(validate(fixture.owner),JSON.stringify(validate.errors)).toBe(true);
    expect(validate({...fixture.owner,instanceId:0})).toBe(false);
  });
  it("retains uncertain bind control authority but locally retires a verified refusal", async () => {
    for (const row of fixture.bindingRetirement) {
      const events: string[] = [];
      let current = true;
      const binding = new ActorDocumentBindingV1(owner, 3n, {
        current: () => current, assertActive: () => { if (!current) throw new Error("presentation retired"); },
        limits: fixture.limits, send: () => {}, deliver: async () => {},
        exchange: async command => {
          events.push(command.operation);
          const refused = command.operation === "bind" && row.result === "refused";
          const receipt = encodeDocumentBackboneControlV1({ ...command, schema: "semio.plugin.document-backbone-binding-receipt.v1", operation: refused ? "refused" : command.operation === "bind" ? "bound" : "retired", ...(refused ? { code: "binding-refused" } : {}) });
          if (command.operation === "bind") {
            if (row.result === "transport") throw new Error("transport lost");
            if (row.result === "duplicate") return [receipt, receipt];
            if (row.result === "replaced") current = false;
          }
          return [receipt];
        },
      });
      await expect(binding.bind()).rejects.toThrow();
      await binding.port.retire();
      expect(deepEqual(events, row.sequence), row.result).toBe(true);
      expect(binding.port.send(binding.port.uri, Uint8Array.of(1))).toBe(false);
    }
  });

  it("publishes only after Bound and waits for exact Retired before releasing the binding", async () => {
    const release = deferred(), events: string[] = [];
    const binding = new ActorDocumentBindingV1(owner, 1n, {
      current: () => true, assertActive: () => {}, limits: fixture.limits,
      send: () => { events.push("send"); }, deliver: async () => { events.push("deliver"); },
      exchange: async command => {
        events.push(command.operation);
        if (command.operation === "bind") await release.promise;
        return [encodeDocumentBackboneControlV1({ ...command, schema: "semio.plugin.document-backbone-binding-receipt.v1", operation: command.operation === "bind" ? "bound" : "retired" })];
      },
    });
    const ready = binding.bind();
    expect(binding.bind()).toBe(ready);
    expect(binding.port.send(binding.port.uri, Uint8Array.of(1))).toBe(false);
    const inbound = binding.port.receive(source, Uint8Array.of(2));
    expect(binding.port.pending).toEqual({ bytes: 1, messages: 1 });
    release.resolve();
    await ready;
    expect(await inbound).toBe(true);
    expect(binding.port.send(binding.port.uri, Uint8Array.of(1))).toBe(true);
    await binding.port.retire();
    expect(binding.port.send(binding.port.uri, Uint8Array.of(1))).toBe(false);
    expect(deepEqual(events, ["bind", "deliver", "send", "retire"])).toBe(true);
  });

  it("retires an in-flight bind without opening admission or accepting duplicate receipts", async () => {
    for (const duplicates of [false, true]) {
      const release = deferred(), events: string[] = [];
      const binding = new ActorDocumentBindingV1(owner, 2n, {
        current: () => true, assertActive: () => {}, limits: fixture.limits,
        send: () => { events.push("send"); }, deliver: async () => {},
        exchange: async command => {
          events.push(command.operation);
          if (command.operation === "bind") await release.promise;
          const receipt = encodeDocumentBackboneControlV1({ ...command, schema: "semio.plugin.document-backbone-binding-receipt.v1", operation: command.operation === "bind" ? "bound" : "retired" });
          return duplicates && command.operation === "bind" ? [receipt, receipt] : [receipt];
        },
      });
      const ready = binding.bind();
      const observed = ready.then(() => null, (error: unknown) => error);
      const closed = binding.port.retire();
      release.resolve();
      const error = await observed;
      if (duplicates) {
        expect(error).toBeInstanceOf(Error);
        expect((error as Error).message).toContain("actor-document-control.receipt-count");
      } else expect(error).toBeNull();
      await closed;
      expect(binding.port.send(binding.port.uri, Uint8Array.of(1))).toBe(false);
      expect(deepEqual(events, ["bind", "retire"])).toBe(true);
    }
  });

  it("accepts only exact bounded binding receipts with lossless UInt ownership", () => {
    const wireValue = (value: Record<string, unknown>) => ({
      ...value,
      ...(typeof value.instanceId === "number" && Number.isInteger(value.instanceId) && value.instanceId >= 0 ? { instanceId: packUInt(BigInt(value.instanceId)) } : {}),
      ...(typeof value.bindingGeneration === "string" ? { bindingGeneration: packUInt(BigInt(value.bindingGeneration)) } : {}),
    });
    for (const row of bindingFixture.cases) {
      const command = { ...row.command, bindingGeneration: BigInt(row.command.bindingGeneration) };
      const receipt = { ...row.receipt, bindingGeneration: BigInt(row.receipt.bindingGeneration) };
      const commandBytes = encodePackValue(wireValue(row.command));
      const receiptBytes = encodePackValue(wireValue(row.receipt));
      expect(deepEqual(comparable(encodeDocumentBackboneControlV1(command)), comparable(commandBytes)), row.id).toBe(true);
      expect(deepEqual(comparable(decodeDocumentBackboneControlV1(commandBytes)), comparable(command)), row.id).toBe(true);
      expect(deepEqual(comparable(decodeDocumentBackboneControlV1(receiptBytes)), comparable(receipt)), row.id).toBe(true);
      if (receipt.operation === "refused") expect(() => requireDocumentBackboneReceiptV1(receiptBytes, command), row.id).toThrow(receipt.code);
      else expect(() => requireDocumentBackboneReceiptV1(receiptBytes, command), row.id).not.toThrow();
      expect(() => requireDocumentBackboneReceiptV1(receiptBytes, { ...command, bindingGeneration: command.bindingGeneration + 1n })).toThrow();
      expect(() => decodeDocumentBackboneControlV1(Uint8Array.from([...receiptBytes, 0]))).toThrow();
    }
    for (const row of bindingFixture.hostile) expect(() => decodeDocumentBackboneControlV1(encodePackValue(wireValue(row.value))), row.id).toThrow();
    const maximum = { ...bindingFixture.cases[0]!.command, bindingGeneration: 0xffffffffffffffffn };
    expect(decodeDocumentBackboneControlV1(encodeDocumentBackboneControlV1(maximum)).bindingGeneration).toBe(maximum.bindingGeneration);
    expect(() => encodeDocumentBackboneControlV1({ ...maximum, bindingGeneration: maximum.bindingGeneration + 1n })).toThrow();
    expect(() => encodeDocumentBackboneControlV1({ ...maximum, uri: "界".repeat(427) })).toThrow();
    expect(() => decodeDocumentBackboneControlV1(new Uint8Array(bindingFixture.limits.controlBytes + 1))).toThrow();
  });

  it("matches the canonical native OpBinary vectors and rejects hostile records", () => {
    const ajv = new Ajv({strict:true,allErrors:true}).addSchema(bindingSchema), command = ajv.getSchema(`${bindingSchema.$id}#/$defs/DocumentBackboneBindingV1`)!, receipt = ajv.getSchema(`${bindingSchema.$id}#/$defs/DocumentBackboneBindingReceiptV1`)!;
    for (const row of bindingFixture.cases) {expect(command(row.command),JSON.stringify(command.errors)).toBe(true);expect(receipt(row.receipt),JSON.stringify(receipt.errors)).toBe(true);}
    const fromHex = (value: string) => Uint8Array.from(value.match(/../g) ?? [], byte => Number.parseInt(byte, 16));
    for (const row of bindingFixture.codec.golden) {
      const value = row.value;
      const message: BinaryBackboneMessage = value.Genesis
        ? { kind: "genesis", pack: Uint8Array.from(value.Genesis.pack) }
        : value.Mutations
          ? { kind: "mutations", envelopes: Uint8Array.from(value.Mutations.envelopes) }
          : { kind: "ack", opIds: value.Ack!.opIds };
      const encoded = Array.from(encodeBackboneMessage(message));
      const expected = Array.from(fromHex(row.hex));
      expect(encoded, row.id).toEqual(expected);
      if (value.Genesis) expect(() => documentBackboneEffectV1(fromHex(row.hex))).toThrow("actor-document-port.genesis-requires-cold-pair");
      else expect(documentBackboneEffectV1(fromHex(row.hex))).toBe(value.Ack ? "remote-ingest-receipt" : "mutations");
      expect(deepEqual(encoded, expected), row.id).toBe(true);
      expect(deepEqual(comparable(decodeBackboneMessage(fromHex(row.hex))), comparable(message)), row.id).toBe(true);
    }
    for (const row of bindingFixture.codec.hostile) expect(() => decodeBackboneMessage(fromHex(row.hex)), row.id).toThrow();
    expect(() => encodeBackboneMessage({ kind: "mutations", envelopes: new Uint8Array(bindingFixture.dataLimits.hotMessageBytes) })).toThrow();
    expect(() => decodeBackboneMessage(new Uint8Array(4 * 1024 * 1024 + 1))).toThrow();
    for (const hex of ["01020001000cffffffffffffffffff01", "0102ffffffffffffffffff01", "01020001000c010701ff", "010201016101000c010601"]) {
      expect(() => decodeBackboneMessage(fromHex(hex))).toThrow();
    }
  });

  it("validates neutral ownership rows and admits only exact current sources", async () => {
    
    
    
    for (const row of fixture.cases) {
      const sent: number[][] = [], received: number[][] = [];
      const port = new ActorDocumentMessagePortV1(owner, {
        current: () => row.current,
        assertActive: () => { if (!row.activationActive) throw new Error("activation revoked"); },
        send: bytes => { sent.push([...bytes]); },
        deliver: async bytes => { received.push([...bytes]); },
        retire: async () => {},
        limits: fixture.limits,
      });
      if (row.retired) await port.retire();
      expect(port.send(row.uri, Uint8Array.of(1)), row.id).toBe(row.outbound);
      expect(await port.receive({ runtimeKey: row.runtimeKey, clientInstanceId: row.clientInstanceId, scope: { ...owner.scope, spaceId: row.spaceId } }, Uint8Array.of(2)), row.id).toBe(row.inbound);
      expect(deepEqual(sent, row.outbound ? [[1]] : []), row.id).toBe(true);
      expect(deepEqual(received, row.inbound ? [[2]] : []), row.id).toBe(true);
      await port.retire();
    }
  });

  it("retires admission immediately and drains the admitted turn before exact cleanup", async () => {
    const started = deferred(), release = deferred(), events: string[] = [];
    const port = new ActorDocumentMessagePortV1(owner, {
      current: () => true, assertActive: () => {}, send: () => { events.push("send"); },
      deliver: async bytes => { events.push(`deliver:${bytes[0]}`); started.resolve(); await release.promise; events.push(`finished:${bytes[0]}`); },
      retire: async () => { events.push("retire"); }, limits: fixture.limits,
    });
    const first = port.receive(source, Uint8Array.of(1));
    await started.promise;
    const second = port.receive(source, Uint8Array.of(2));
    const retired = port.retire();
    expect(port.retire()).toBe(retired);
    expect(port.send(`actor://${owner.runtimeKey}`, Uint8Array.of(3))).toBe(false);
    expect(events).toEqual(["deliver:1"]);
    release.resolve();
    expect(await first).toBe(false);
    expect(await second).toBe(false);
    await retired;
    expect(deepEqual(events, fixture.retirement)).toBe(true);
    expect(port.pending).toEqual({ bytes: 0, messages: 0 });
  });

  it("drains an admitted command's outbound effects before retiring its exact port", async () => {
    const events: string[] = [];
    let active = true;
    const port = new ActorDocumentMessagePortV1(owner, {
      current: () => active, assertActive: () => {}, limits: fixture.limits,
      send: bytes => { events.push(`send:${bytes[0]}`); }, deliver: async () => {},
      retire: async () => { events.push("retire"); },
    });
    const turn = port.acquireTurn()!;
    const retired = port.retire();
    expect(port.acquireTurn()).toBeNull();
    expect(port.send(port.uri, Uint8Array.of(1))).toBe(false);
    expect(port.sendRefusal()).toBe("closing");
    expect(turn.send("actor://foreign", Uint8Array.of(2))).toBe(false);
    expect(turn.send(port.uri, Uint8Array.of(3))).toBe(true);
    await Promise.resolve();
    expect(events).toEqual(["send:3"]);
    turn.release();
    turn.release();
    await retired;
    expect(turn.send(port.uri, Uint8Array.of(4))).toBe(false);
    expect(turn.sendRefusal()).toBe("released");
    expect(deepEqual(events, fixture.turnRetirement)).toBe(true);
    const stale = new ActorDocumentMessagePortV1(owner, { current: () => active, assertActive: () => {}, limits: fixture.limits, send: () => { events.push("stale"); }, deliver: async () => {}, retire: async () => {} });
    const staleTurn = stale.acquireTurn()!;
    active = false;
    expect(staleTurn.send(stale.uri, Uint8Array.of(5))).toBe(false);
    expect(staleTurn.sendRefusal()).toBe("source-stale");
    staleTurn.release();
    await stale.retire();
  });

  it("routes a reserved job completion through its parent turn while the port retires", async () => {
    const events: string[] = [];
    const payload = encodeBackboneMessage({kind: "ack", opIds: []});
    const port = new ActorDocumentMessagePortV1(owner, {
      current: () => true, assertActive: () => {}, limits: {messageBytes: 4096, pendingBytes: 4096, pendingMessages: 2},
      send: bytes => { expect(deepEqual(bytes, payload)).toBe(true); events.push("send:3"); }, deliver: async () => {}, retire: async () => { events.push("retire"); },
    });
    const turn = port.acquireTurn()!;
    let retirement: Promise<void> | undefined;
    const actorId = owner.actorId;
    const activation = { actorId, activationGeneration: owner.activationGeneration, assertActive: () => {} };
    const scope = {
      pluginId: "test", state: { disposing: false }, closingInstances: new Set(), actorIdByInstance: new Map([[owner.instanceId, actorId]]),
      documentBindings: new Map([[owner.instanceId, {port}]]), turnOutcomes: [],
      unsolicitedHostEffects: { publish: (_instance: number, effects: unknown[]) => { expect(effects).toEqual([]); } },
      shardClient: { captureActorActivation: () => activation, startJob: async () => { retirement = port.retire(); }, stepJob: async () => ({status: "done", value: Uint8Array.of(0)}), cancelJob: async () => {} },
    };
    const instances = {requireActorId: () => actorId, submitTurn: async () => ({uiPatches: [], nextWake: null, status: {tag: "idle"}, effects: [{tag: "send-message", val: {target: {tag: "backbone", val: port.uri}, payload}}]})};
    const driver = createSpawnedJobDriver(scope as never, instances as never, {acceptUiPatches: async () => []} as never, {drainTypedOperations: async () => {}});
    await driver.commitReservedToolSpawnsWhileSerialized(owner.instanceId, actorId, [{tag: "spawn-job", val: {job: 1n, kind: FRAMEWORK_RESERVED_JOB_KIND, input: Uint8Array.of(1)}}], turn, activation);
    expect(events).toEqual(["send:3"]);
    turn.release();
    await retirement;
    expect(deepEqual(events, fixture.turnRetirement)).toBe(true);
  });

  it("bounds retained bytes and messages, owns admitted bytes, and releases reservations after failure", async () => {
    const started = deferred(), release = deferred(), received: number[][] = [];
    let fail = true;
    const port = new ActorDocumentMessagePortV1(owner, {
      current: () => true, assertActive: () => {}, send: () => {},
      deliver: async bytes => { received.push([...bytes]); started.resolve(); await release.promise; if (fail) { fail = false; throw new Error("guest failed"); } },
      retire: async () => {}, limits: fixture.limits,
    });
    const bytes = Uint8Array.of(1, 2, 3);
    const first = port.receive(source, bytes);
    const failed = first.then(() => null, (error: unknown) => error);
    bytes.fill(9);
    await started.promise;
    const second = port.receive(source, Uint8Array.of(4, 5, 6));
    await expect(port.receive(source, Uint8Array.of(7))).rejects.toThrow("actor-document-port.capacity");
    await expect(port.receive(source, new Uint8Array(5))).rejects.toThrow("actor-document-port.message-size");
    expect(() => port.send(`actor://${owner.runtimeKey}`, new Uint8Array(5))).toThrow("actor-document-port.message-size");
    expect(port.pending).toEqual({ bytes: 6, messages: 2 });
    release.resolve();
    const error = await failed;
    expect(error).toBeInstanceOf(Error);
    expect((error as Error).message).toContain("guest failed");
    expect(await second).toBe(true);
    expect(deepEqual(received, [[1, 2, 3], [4, 5, 6]])).toBe(true);
    await port.retire();
    expect(port.pending).toEqual({ bytes: 0, messages: 0 });
  });
});
