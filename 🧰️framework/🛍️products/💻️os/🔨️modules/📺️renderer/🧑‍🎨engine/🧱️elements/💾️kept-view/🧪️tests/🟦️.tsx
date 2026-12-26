/** 💾️ The view kept per document and window: read back whole or not at all, bounded, never shared between documents or windows, and put back once the document has opened. Ajv reads the camera cases by the same schema. */
import Ajv2020 from "ajv/dist/2020";
import { act, createElement } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { createKeptViewsV1, KEPT_VIEW_DOCUMENTS, KEPT_VIEW_INDEX_KEY, KeptViewDocumentContext, keptViewStorageKeyV1, useKeptViewV1 } from "../🟦️.ts";
import { isKeptMapCameraV1 } from "../../🧭️TiledMapHost/📐️map-parsing/🟦️.ts";
import { isKeptWorldCameraV1 } from "../../🌐️World3dHost/🔭️scene-schema/🟦️.ts";
import fixture from "./🔣️.json";

const memory = () => {
  const values = new Map<string, string>();
  return { values, getItem: (key: string) => values.get(key) ?? null, setItem: (key: string, value: string) => void values.set(key, value), removeItem: (key: string) => void values.delete(key) };
};
const text = (view: unknown): view is string => typeof view === "string";
const refused = { getItem: (): string => { throw new Error("refused"); }, setItem: (): void => { throw new Error("refused"); }, removeItem: (): void => { throw new Error("refused"); } };

describe("kept view", () => {
  it.each(fixture.cases)("world camera $id", ({ kept, read }) => {
    const storage = memory();
    if (kept !== null) storage.values.set(keptViewStorageKeyV1("document"), `{"window":${kept}}`);
    let oracle = false;
    try { oracle = new Ajv2020({ strict: false }).validate(fixture.schema, JSON.parse(kept ?? "null")); } catch { oracle = false; }
    expect(createKeptViewsV1(storage).recall("document", "window", isKeptWorldCameraV1) !== null).toBe(read);
    expect(oracle).toBe(read);
  });

  it.each(fixture.map)("map camera $id", ({ view, read }) => {
    expect(isKeptMapCameraV1(view)).toBe(read);
  });

  it.each(fixture.sessions)("$id", ({ steps }) => {
    const storage = memory();
    const tabs = new Map<number, ReturnType<typeof createKeptViewsV1>>();
    for (const step of steps as readonly { tab: number; remember?: [string | null, string, string]; recall?: [string, string]; expect?: string | null; forget?: string }[]) {
      const views = tabs.get(step.tab) ?? tabs.set(step.tab, createKeptViewsV1(storage)).get(step.tab)!;
      if (step.remember) views.remember(...step.remember);
      if (step.forget !== undefined) views.forget(step.forget);
      if (step.recall) expect(views.recall(...step.recall, text)).toBe(step.expect);
    }
  });

  it("keeps the newest documents only", () => {
    const storage = memory();
    const views = createKeptViewsV1(storage);
    for (let at = 0; at <= KEPT_VIEW_DOCUMENTS; at += 1) views.remember(`d${at}`, "shape", "a");
    expect(storage.values.has(keptViewStorageKeyV1("d0"))).toBe(false);
    expect(storage.values.has(keptViewStorageKeyV1("d1"))).toBe(true);
    expect(JSON.parse(storage.values.get(KEPT_VIEW_INDEX_KEY)!)).toHaveLength(KEPT_VIEW_DOCUMENTS);
    expect(storage.values.size).toBe(KEPT_VIEW_DOCUMENTS + 1);
  });

  it("stays silent when the storage refuses", () => {
    const views = createKeptViewsV1(refused);
    expect(() => { views.remember("first", "shape", "a"); views.forget("second"); }).not.toThrow();
    expect(views.recall("first", "shape", text)).toBe("a");
    expect(views.recall("second", "shape", text)).toBeNull();
  });

  it("puts the view back once the document has opened and keeps only views chosen after that", async () => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const storage = memory();
    createKeptViewsV1(storage).remember("first", "shape", "kept");
    const views = createKeptViewsV1(storage);
    let state: object | null = {};
    const listeners = new Set<() => void>();
    const opening = { get: () => state as never, subscribe: (listener: () => void) => (listeners.add(listener), () => void listeners.delete(listener)) };
    const applied: string[] = [];
    let remember!: (view: string, moved: boolean) => void;
    const Window = () => ((remember = useKeptViewV1("shape", text, (view) => void applied.push(view), views, opening)), null);
    const root = createRoot(document.createElement("div"));
    await act(async () => root.render(createElement(KeptViewDocumentContext.Provider, { value: "first" }, createElement(Window))));
    remember("boot", false);
    expect(applied).toEqual([]);
    await act(async () => { state = null; listeners.forEach((listener) => listener()); });
    expect(applied).toEqual(["kept"]);
    expect(createKeptViewsV1(storage).recall("first", "shape", text)).toBe("kept");
    remember("moved", true);
    expect(createKeptViewsV1(storage).recall("first", "shape", text)).toBe("moved");
    await act(async () => root.unmount());
  });
});
