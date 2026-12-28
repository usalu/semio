import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import JSON5 from "json5";
import { installPageRuntimeAssets } from "../🟦️.ts";
import fixture from "./sharing.json";

test("concurrent page installs share only in-flight reads and keep independent bytes", async () => {
  expect(JSON5.parse(readFileSync(new URL("./sharing.json", import.meta.url), "utf8"))).toEqual(fixture);
  const location = Object.getOwnPropertyDescriptor(globalThis, "location"), fetchBefore = globalThis.fetch;
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const requests: string[] = [], installed: number[][] = [], outlines: number[][] = [];
  Object.defineProperty(globalThis, "location", { configurable: true, value: new URL(fixture.base) });
  globalThis.fetch = (async (input: string | URL | Request) => { requests.push(String(input)); await gate; return new Response(Uint8Array.from(fixture.assetBytes)); }) as typeof fetch;
  const bindings = () => ({ semioSetRuntimeAssets: (...bytes: Uint8Array[]) => { installed.push([...bytes[0]!]); bytes[0]![0] = 0; }, semioSetEmojiOutlineFace: (bytes: Uint8Array) => { outlines.push([...bytes]); bytes[0] = 0; return true; } });
  try {
    const first = installPageRuntimeAssets(bindings()), second = installPageRuntimeAssets(bindings());
    expect(requests).toHaveLength(fixture.required + fixture.optional);
    expect(new Set(requests).size).toBe(requests.length);
    release(); await Promise.all([first, second]);
    expect(installed).toEqual([fixture.assetBytes, fixture.assetBytes]);
    expect(outlines).toEqual([fixture.assetBytes, fixture.assetBytes]);
    await installPageRuntimeAssets(bindings());
    expect(requests).toHaveLength(2 * (fixture.required + fixture.optional));
  } finally { release(); globalThis.fetch = fetchBefore; if (location) Object.defineProperty(globalThis, "location", location); else Reflect.deleteProperty(globalThis, "location"); }
});

test("a failed shared page read leaves no partial install and a later attempt retries", async () => {
  const location = Object.getOwnPropertyDescriptor(globalThis, "location"), fetchBefore = globalThis.fetch, errorBefore = console.error;
  let requests = 0, installs = 0, failed = true;
  Object.defineProperty(globalThis, "location", { configurable: true, value: new URL(fixture.base) });
  console.error = () => {};
  globalThis.fetch = (async () => { requests++; return failed ? new Response("failed", { status: 503 }) : new Response(Uint8Array.from(fixture.assetBytes)); }) as typeof fetch;
  try {
    const bindings = { semioSetRuntimeAssets: () => { installs++; } };
    await Promise.all([installPageRuntimeAssets(bindings), installPageRuntimeAssets(bindings)]);
    expect(installs).toBe(0); expect(requests).toBe(fixture.required);
    failed = false;
    await installPageRuntimeAssets(bindings);
    expect(installs).toBe(1); expect(requests).toBe(fixture.required * 2);
  } finally { globalThis.fetch = fetchBefore; console.error = errorBefore; if (location) Object.defineProperty(globalThis, "location", location); else Reflect.deleteProperty(globalThis, "location"); }
});
