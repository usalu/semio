import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { DecodedModelCache } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🟦️.ts";

type Group = { readonly identifier: string };
type Load = { readonly url: string; readonly signal: AbortSignal; finish(identifier: string, bytes: number): void };
type Wait = (url: string, signal?: AbortSignal) => Promise<Group>;

const live = readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx", import.meta.url), "utf8");
const reviewed = JSON.parse(readFileSync(new URL("./bim-icon-cache-layer-0735.json", import.meta.url), "utf8"))[0];
const exact = readFileSync(new URL("./🗑️generated/sheet-objects/" + reviewed.after, import.meta.url), "utf8");
if (Bun.SHA256.hash(exact, "hex") !== reviewed.after) throw Error("The projected cache object changed");

function fixture(full: string) {
  const start = "function loadGlbGroup(url: string): IconGlbLoad";
  const end = "\n}\n\n";
  const waitStart = full.indexOf("function waitForGlbGroup", full.indexOf(start));
  const stop = full.indexOf(end, waitStart);
  if (full.split(start).length !== 2 || waitStart < 0 || stop < 0) throw Error("Cannot identify the cache waiter functions");
  const source = full.slice(full.indexOf(start), stop + end.length);
  const compiled = new Bun.Transpiler({ loader: "ts" }).transformSync(source);
  const loads = new Map(), modelBytes = new WeakMap<Group, number>();
  const cache = new DecodedModelCache<Group>(64, 128 * 1024 * 1024);
  const flights: Load[] = [];
  const fetch = (url: string, signal: AbortSignal) => new Promise<Group>(resolve => {
    flights.push({ url, signal, finish(identifier, bytes) {
      const group = { identifier };
      modelBytes.set(group, bytes);
      resolve(group);
    } });
  });
  const create = new Function("ICON_RENDER_GLB_LOADS", "ICON_RENDER_GLB_CACHE", "ICON_RENDER_GLB_BYTES", "fetchGlbGroup", compiled + "\nreturn waitForGlbGroup;");
  return { wait: create(loads, cache, modelBytes, fetch) as Wait, flights, loads };
}

for (const [mode, source] of [["live", live], ["release", exact]] as const) describe(mode + " icon-cache loader", () => {
  test("a single cancelled consumer leaves a shared decode running and the result is reused", async () => {
    const { wait, flights } = fixture(source);
    const controller = new AbortController();
    const first = wait("model", controller.signal);
    const cancelled = first.then(() => { throw Error("One consumer unexpectedly completed"); }, (error: Error) => error);
    const second = wait("model");
    await Promise.resolve();
    expect(flights).toHaveLength(1);
    controller.abort(new Error("one consumer cancelled"));
    expect((await cancelled).message).toBe("one consumer cancelled");
    expect(flights[0]!.signal.aborted).toBe(false);
    flights[0]!.finish("shared", 10_000);
    const group = await second;
    expect(await wait("model")).toBe(group);
    expect(flights).toHaveLength(1);
  });

  test("completion from a retired load cannot replace the retry", async () => {
    const { wait, flights } = fixture(source);
    const controller = new AbortController();
    const first = wait("model", controller.signal);
    const cancelled = first.then(() => { throw Error("The last consumer unexpectedly completed"); }, (error: Error) => error);
    await Promise.resolve();
    controller.abort(new Error("last consumer cancelled"));
    expect((await cancelled).message).toBe("last consumer cancelled");
    expect(flights[0]!.signal.aborted).toBe(true);
    const retry = wait("model");
    await Promise.resolve();
    expect(flights).toHaveLength(2);
    flights[0]!.finish("retired", 20_000);
    flights[1]!.finish("retry", 20_000);
    expect((await retry).identifier).toBe("retry");
    expect((await wait("model")).identifier).toBe("retry");
  });

  test("decoded models with invalid or oversized weights remain usable and never block a fresh load", async () => {
    const { wait, flights, loads } = fixture(source);
    for (const [i, weight] of [1.5, 129 * 1024 * 1024].entries()) {
      const current = wait("model");
      await Promise.resolve();
      expect(flights).toHaveLength(i + 1);
      flights[i]!.finish(String(i), weight);
      expect((await current).identifier).toBe(String(i));
      expect(loads.size).toBe(0);
    }
    const third = wait("model");
    await Promise.resolve();
    expect(flights).toHaveLength(3);
    flights[2]!.finish("stored", 100_000);
    expect(await wait("model")).toBe(await third);
  });
});
