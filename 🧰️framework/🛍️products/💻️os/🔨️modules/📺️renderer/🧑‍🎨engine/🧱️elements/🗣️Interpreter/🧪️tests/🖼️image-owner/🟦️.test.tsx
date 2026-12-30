import * as React from "react";
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, test, vi } from "vitest";
import { WINDOW_RESOURCE, windowResourceOwner, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { ImageView } from "../../🔤️display-views/🟦️.tsx";
import { LocalDocumentOwnerContext, LocalDocumentOwnerRegistryV1, LocalDocumentWindowContext } from "../../🧭️local-document-owner/🟦️.ts";
import { TreeWindowContext } from "../../🪟️tree-windows/🟦️.ts";
import fixture from "./🔣️.json";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });
for (const stage of ["completed", "pending"] as const) for (const change of ["window", "node", "document", "retired"] as const) test(`${change} owner changes while decode is ${stage}`, async () => {
  const encoded = fixture.image, size = new TextEncoder().encode(encoded).length;
  const src = `${WINDOW_RESOURCE.prefix}${windowResourceOwner(fixture.window, fixture.key)}.${windowResourceTextDigest([encoded])}.${size}.1`;
  const record = { id: 0, key: fixture.key, component: { type: "image", src, sourceBodyBytes: size, alt: "Texture preview" }, children: [1] } as never;
  const nodes = new Map<number, unknown>([[1, { id: 1, key: src, component: { type: "container" }, children: [2] }], [2, { id: 2, key: "part", component: { type: "text", value: encoded }, children: [] }]]);
  const store = { subscribeRevision: () => () => {}, getRevisionSnapshot: () => 0, getNodeSnapshot: (id: number) => nodes.get(id) } as never;
  const identity = { pluginId: "gltf", appId: "editor", sessionInstanceId: 1, runtimeKey: "doc", clientInstanceId: "client" };
  const registry = new LocalDocumentOwnerRegistryV1();
  const owner = registry.acquire(identity);
  const replacement = new LocalDocumentOwnerRegistryV1().acquire(identity);
  const requests = vi.fn();
  const tree = { bodyKey: "body", openStates: {}, setOpen: () => {}, setFormPage: requests, reportWindows: () => {} };
  const originalURL = globalThis.URL; let serial = 0; const create = vi.fn(() => `blob:owned-${++serial}`); const revoke = vi.fn();
  vi.stubGlobal("URL", Object.assign(class extends originalURL {}, { createObjectURL: create, revokeObjectURL: revoke }));
  const replies: ((value: { blob: () => Promise<Blob> }) => void)[] = [], signals: AbortSignal[] = [];
  vi.stubGlobal("fetch", vi.fn((_input: unknown, init: { signal: AbortSignal }) => { signals.push(init.signal); return new Promise(resolve => replies.push(resolve)); }));
  const finish = async (index: number) => { replies[index]!({ blob: async () => new Blob(["image"]) }); await Promise.resolve(); await Promise.resolve(); };
  const element = (windowId: string, key: string, local = owner) => <TreeWindowContext.Provider value={tree}><LocalDocumentOwnerContext.Provider value={local}><LocalDocumentWindowContext.Provider value={windowId}><ImageView record={{ ...(record as object), key } as never} store={store} /></LocalDocumentWindowContext.Provider></LocalDocumentOwnerContext.Provider></TreeWindowContext.Provider>;
  const view = render(element(fixture.window, fixture.key));
  expect(signals).toHaveLength(1);
  if (stage === "completed") await act(async () => { await finish(0); });
  const image = view.container.querySelector("img")!;
  if (stage === "completed") expect(image.getAttribute("src")).toBe("blob:owned-1");
  await act(async () => { view.rerender(element(fixture.window, fixture.key)); });
  expect(signals[0]!.aborted).toBe(false);
  await act(async () => {
    if (change === "retired") registry.retire(identity);
    else view.rerender(element(change === "window" ? fixture.other : fixture.window, change === "node" ? "other-thumbnail" : fixture.key, change === "document" ? replacement : owner));
  });
  expect(view.container.querySelector("img")!.getAttribute("src")).toBeNull();
  expect(signals[0]!.aborted).toBe(true);
  if (stage === "pending") await act(async () => { await finish(0); });
  expect(view.container.querySelector("img")!.getAttribute("src")).toBeNull();
  expect(create).toHaveBeenCalledTimes(stage === "completed" ? 1 : 0);
  expect(revoke).toHaveBeenCalledTimes(stage === "completed" ? 1 : 0);
  if (change === "document") {
    expect(signals).toHaveLength(2);
    await act(async () => { await finish(1); });
    expect(view.container.querySelector("img")!.getAttribute("src")).toBe(stage === "completed" ? "blob:owned-2" : "blob:owned-1");
  }
});


test("fixture contains an independently decoded image", async () => {
  const sharp = (await import("sharp")).default;
  const metadata = await sharp(Buffer.from(fixture.image.split(",")[1]!, "base64")).metadata();
  expect([metadata.format, metadata.width, metadata.height]).toEqual(["png", 4, 2]);
});


test("same owner keeps a resource reader across page updates", async () => {
  const text = fixture.image + "A".repeat(WINDOW_RESOURCE.pageBytes);
  const pages = [text.slice(0, WINDOW_RESOURCE.pageBytes), text.slice(WINDOW_RESOURCE.pageBytes)];
  const prefix = `${WINDOW_RESOURCE.prefix}${windowResourceOwner(fixture.window, fixture.key)}.${windowResourceTextDigest(pages)}.${text.length}`;
  const nodes = new Map<number, unknown>();
  const store = { subscribeRevision: () => () => {}, getRevisionSnapshot: () => 0, getNodeSnapshot: (id: number) => nodes.get(id) } as never;
  const requests = vi.fn(), tree = { bodyKey: "body", openStates: {}, setOpen: () => {}, setFormPage: requests, reportWindows: () => {} };
  const originalURL = globalThis.URL, create = vi.fn(() => "blob:paged"), revoke = vi.fn();
  vi.stubGlobal("URL", Object.assign(class extends originalURL {}, { createObjectURL: create, revokeObjectURL: revoke }));
  const fetcher = vi.fn(async () => ({ blob: async () => new Blob(["image"]) })); vi.stubGlobal("fetch", fetcher);
  const element = (index: number) => {
    const src = `${prefix}.${index}`, payload = pages[index - 1]!;
    nodes.set(1, { id: 1, key: src, component: { type: "container" }, children: [2] });
    nodes.set(2, { id: 2, key: "part", component: { type: "text", value: payload }, children: [] });
    const record = { id: 0, key: fixture.key, component: { type: "image", src, sourceBodyBytes: payload.length, alt: "Texture preview" }, children: [1] } as never;
    return <TreeWindowContext.Provider value={tree}><LocalDocumentWindowContext.Provider value={fixture.window}><ImageView record={record} store={store} /></LocalDocumentWindowContext.Provider></TreeWindowContext.Provider>;
  };
  const view = render(element(1));
  expect(requests).toHaveBeenCalledWith(prefix, 2);
  expect(fetcher).not.toHaveBeenCalled();
  await act(async () => { view.rerender(element(2)); await Promise.resolve(); await Promise.resolve(); });
  expect(fetcher).toHaveBeenCalledOnce();
  expect(view.container.querySelector("img")!.getAttribute("src")).toBe("blob:paged");
  view.unmount();
  expect(revoke).toHaveBeenCalledWith("blob:paged");
});
