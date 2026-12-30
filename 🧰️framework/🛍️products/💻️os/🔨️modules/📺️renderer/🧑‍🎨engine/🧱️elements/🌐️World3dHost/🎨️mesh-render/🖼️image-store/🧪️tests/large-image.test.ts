import { expect, test } from "bun:test";
import { createWorldImageStore, type WorldImageDecoder } from "../🟦️.ts";
import fixture from "./large-image.json";

const bytes = Buffer.from(Uint8Array.from({ length: fixture.bytes }, (_, at) => (at * fixture.stride + fixture.offset) & 255));
const encoded = bytes.toString("base64");
const chunks = [0, ...fixture.whitespaceAt, encoded.length];
const base64 = chunks.slice(1).map((end, at) => encoded.slice(chunks[at], end)).join(" \r\n\t");
const picture = { key: "image-key", mime: "image/png", base64 };
const variant = { srgb: true, channel: 0 };
const implementation = (decode: WorldImageDecoder) => {
  const turns: (() => void)[] = [];
  const sweeps: (() => void)[] = [];
  const store = createWorldImageStore(decode, sweep => sweeps.push(sweep), () => new Promise(resolve => turns.push(resolve)));
  const advance = async () => {
    const turn = turns.shift();
    expect(turn).toBeDefined();
    turn!();
    await Promise.resolve();
  };
  return { store, turns, sweeps, advance };
};

test("a large image yields before each decoded page and before the browser decoder starts", async () => {
  const calls: Uint8Array[] = [];
  const { store, turns, advance } = implementation(async input => {
    calls.push(input);
    return { width: 1, height: 1, close: () => {} };
  });
  const image = store.acquire(picture, variant);
  expect(calls).toHaveLength(0);
  expect(turns).toHaveLength(1);
  const ready = new Promise<string | undefined>(resolve => image.whenReady(resolve));
  for (let page = 0; page < fixture.transportTurns - 1; page++) {
    await advance();
    expect(calls).toHaveLength(0);
    expect(turns).toHaveLength(1);
  }
  await advance();
  expect(await ready).toBeUndefined();
  expect(calls).toHaveLength(1);
  expect(Buffer.from(calls[0]!)).toEqual(bytes);
  expect(turns).toHaveLength(0);
  image.release();
});

test("sharing retains a paged decode until the last live lease is released", async () => {
  const decoded: Uint8Array[] = [];
  const { store, turns, sweeps, advance } = implementation(async input => {
    decoded.push(input);
    return { width: 1, height: 1, close: () => {} };
  });
  const first = store.acquire(picture, variant);
  const shared = store.acquire(picture, { ...variant, channel: 1 });
  expect(turns).toHaveLength(1);
  first.whenReady(() => { throw new Error("released lease received readiness"); });
  first.release();
  await advance();
  expect(store.size).toBe(1);
  expect(turns).toHaveLength(1);
  shared.release();
  expect(sweeps).toHaveLength(1);
  await advance();
  expect(store.size).toBe(0);
  expect(turns).toHaveLength(0);
  expect(decoded).toHaveLength(0);

  const reopened = store.acquire(picture, variant);
  const ready = new Promise<string | undefined>(resolve => reopened.whenReady(resolve));
  for (let page = 0; page < fixture.transportTurns; page++) await advance();
  expect(await ready).toBeUndefined();
  expect(decoded).toHaveLength(1);
  expect(Buffer.from(decoded[0]!)).toEqual(bytes);
  reopened.release();
});

test("a retired page turn cannot discard a replacement with the same key", async () => {
  const decoded: Uint8Array[] = [];
  const { store, turns, sweeps, advance } = implementation(async input => {
    decoded.push(input);
    return { width: 1, height: 1, close: () => {} };
  });
  const departed = store.acquire(picture, variant);
  departed.release();
  sweeps.shift()!();
  const replacement = store.acquire({ ...picture, base64: encoded.replace(/=+$/, "") }, variant);
  const ready = new Promise<string | undefined>(resolve => replacement.whenReady(resolve));
  expect(turns).toHaveLength(2);
  await advance();
  expect(turns).toHaveLength(1);
  expect(store.size).toBe(1);
  expect(decoded).toHaveLength(0);
  for (let page = 0; page < fixture.transportTurns; page++) await advance();
  expect(await ready).toBeUndefined();
  expect(decoded).toHaveLength(1);
  expect(Buffer.from(decoded[0]!)).toEqual(bytes);
  replacement.release();
});

test("padding followed by another nonempty page reports a decode fault", async () => {
  const { store, advance } = implementation(async () => { throw new Error("unexpected browser decode"); });
  const malformed = {
    ...picture, key: "malformed",
    base64: encoded.slice(0, fixture.pageCharacters - 4) + "YQ==" + encoded.slice(fixture.pageCharacters),
  };
  const lease = store.acquire(malformed, variant);
  const ready = new Promise<string | undefined>(resolve => lease.whenReady(resolve));
  await advance();
  await advance();
  expect(await ready).toContain("padding");
  lease.release();
});
