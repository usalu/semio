import { expect, test } from "bun:test";
import budget from "../../🧬️schema/🔣️.json" with { type: "json" };
import cases from "../🧫️fixtures/🔣️.json" with { type: "json" };
import wire from "../🧫️fixtures/🪢️wire.json" with { type: "json" };
import { encodePackValue } from "../../../../🎁️packs/🟦️.ts";
import { GUEST_MEMORY_GRANT_V1, guestMemoryGrantBytesV1, guestMemoryQuotasV1, grantWasmMemoryStreamV1, type GuestMemoryDeviceClassV1 } from "../🟦️.ts";

const PAGE = GUEST_MEMORY_GRANT_V1.pageBytes, MIB = 1048576, LINKED = budget.properties.maximumBytes.const;
const guest = (...limits: number[]) => new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 5, limits.length + 1, 1, ...limits, 7, 10, 1, 6, 109, 101, 109, 111, 114, 121, 2, 0]);
const LINKED_GUEST = guest(1, 1, 128, 128, 1);
const grant = async (module: Uint8Array, maximum: number) => new Uint8Array(await new Response(grantWasmMemoryStreamV1(new Response(module).body!, maximum)).arrayBuffer());
const memoryOf = async (module: Uint8Array) => (await WebAssembly.instantiate(module as BufferSource)).instance.exports["memory"] as WebAssembly.Memory;

test("a grant is what the plugin wants or the default, capped by the device and never under its minimum", () => {
  for (const { device, grantedBytes, ...declared } of cases) {
    const grant = () => guestMemoryGrantBytesV1(declared, device as GuestMemoryDeviceClassV1);
    if (grantedBytes === null) expect(grant).toThrow("guest-memory.minimum-unavailable");
    else expect(grant()).toBe(grantedBytes);
  }
  expect(() => guestMemoryGrantBytesV1({ wantedBytes: 1 }, "desktop")).toThrow("guest-memory.declaration-invalid");
});

test("a guest linked at the default grows past it under a larger grant", async () => {
  expect((await memoryOf(LINKED_GUEST)).buffer.byteLength).toBe(PAGE);
  const memory = await memoryOf(await grant(LINKED_GUEST, 2048 * MIB));
  memory.grow(LINKED / PAGE);
  expect(memory.buffer.byteLength).toBeGreaterThan(LINKED);
  expect(() => memory.grow(LINKED / PAGE)).toThrow(RangeError);
});

test("the same guest is refused past a grant of the default or less", async () => {
  for (const granted of [LINKED, 4 * PAGE]) {
    const memory = await memoryOf(await grant(LINKED_GUEST, granted));
    memory.grow(granted / PAGE - 1);
    expect(() => memory.grow(1)).toThrow(RangeError);
  }
});

test("a module that declares the grant is untouched and an unbounded one is bounded", async () => {
  expect(await grant(LINKED_GUEST, LINKED)).toEqual(LINKED_GUEST);
  const memory = await memoryOf(await grant(guest(0, 1), 2 * PAGE));
  expect(() => memory.grow(2)).toThrow(RangeError);
});

test("the grant travels to the guest as an exact unsigned integer, never as a float", () => {
  const hex = (value: unknown) => Buffer.from(encodePackValue(value)).toString("hex");
  expect(hex(guestMemoryQuotasV1(wire.grantedBytes))).toBe(wire.quotasHex);
  expect(hex({ memoryBytes: wire.grantedBytes })).toBe(wire.floatHex);
  expect(guestMemoryQuotasV1(null)).toEqual({});
});

test("a fragmented module compiles with the same bounded memory", async () => {
  let index = 0;
  const source = new ReadableStream<Uint8Array>({
    pull(controller) {
      if (index === LINKED_GUEST.length) controller.close();
      else controller.enqueue(LINKED_GUEST.subarray(index, ++index));
    },
  });
  const reply = new Response(grantWasmMemoryStreamV1(source, 3 * PAGE), { headers: { "content-type": "application/wasm" } });
  const { exports } = await WebAssembly.instantiate(await WebAssembly.compileStreaming(reply));
  const memory = exports.memory as WebAssembly.Memory;
  expect(memory.grow(2)).toBe(1);
  expect(() => memory.grow(1)).toThrow(RangeError);
  expect(source.locked).toBe(false);
});

test("a refused memory minimum cancels the unread payload", async () => {
  let cancelled: unknown;
  let pulls = 0;
  const source = new ReadableStream<Uint8Array>({
    start(controller) { controller.enqueue(guest(0, 2).subarray(0, 13)); },
    pull() { pulls++; },
    cancel(reason) { cancelled = reason; },
  }, { highWaterMark: 0 });
  await expect(new Response(grantWasmMemoryStreamV1(source, PAGE)).arrayBuffer()).rejects.toThrow("guest-memory.minimum-exceeds-grant");
  expect(cancelled).toBeInstanceOf(Error);
  expect(pulls).toBe(0);
  expect(source.locked).toBe(false);
});
