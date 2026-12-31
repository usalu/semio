import * as React from "react";
import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { UiI18nProvider, createShellI18nInstance, disposeShellI18nInstance } from "@semio-tech/ui-react/source";
import { afterEach, expect, test, vi } from "vitest";
import { retryWorldCancelledTextures, useWorldMeshVisuals } from "../../🧱️instance-layers/🟦️.tsx";
import { createComponentVisualBarrierV1 } from "../../🧱️instance-layers/🤝️component-preview-group/🧱️visual-barrier.ts";
import { worldTextureRetryMatchesV1 } from "../../🧱️instance-layers/🧶️texture-retry/🟦️.ts";
import { WorldSurfaceStatusPane } from "../../🎯️marquee-and-bridges/🟦️.tsx";
import fixture from "./retry-texture.json";
import { createWorldImageStore } from "../../🎨️mesh-render/🖼️image-store/🟦️.ts";

afterEach(() => { cleanup(); vi.runAllTimers(); vi.useRealTimers(); vi.unstubAllGlobals(); });

for (const moveFocus of [false, true]) test(`${fixture.name} (focus moved: ${moveFocus})`, async () => {
  vi.useFakeTimers();
  let finish!: (image: ImageBitmap) => void;
  const held = new Promise<ImageBitmap>(resolve => { finish = resolve; });
  vi.stubGlobal("createImageBitmap", vi.fn(() => held));
  const meshes = [{ id: fixture.image, image: { mime: fixture.mime, base64: fixture.base64 } }, { id: "mesh", data: { positions: [0,0,0,1,0,0,0,1,0], normals: [], indices: [0,1,2], uvs: [0,0,1,0,0,1] }, material: { baseColorTexture: fixture.image } }];
  const latest = new Map<string, ReturnType<typeof useWorldMeshVisuals>>();
  function Probe({ name }: { name: string }) {
    const visuals = useWorldMeshVisuals(meshes, 0);
    latest.set(name, visuals);
    return <section aria-label={name}><WorldSurfaceStatusPane visuals={visuals} locale="en" onRetry={() => retryWorldCancelledTextures(visuals)} /></section>;
  }
  const locale = createShellI18nInstance("en");
  try {
    const view = render(<UiI18nProvider instance={locale}><div data-shell-id="one"><button>Before</button><Probe name="one" /><Probe name="two" /><button>After</button></div></UiI18nProvider>);
    const one = view.getByRole("region", { name: "one" });
    const two = view.getByRole("region", { name: "two" });
    const before = view.getByRole("button", { name: "Before" }), after = view.getByRole("button", { name: "After" });
    before.focus();
    const geometry = latest.get("one")!.get("mesh")!.geometry;
    const cancel = one.querySelector<HTMLButtonElement>("button")!; cancel.focus();
    expect(cancel.textContent).toBe("Cancel");
    expect(two.querySelector("button")?.textContent).toBe("Cancel");
    act(() => { fireEvent.click(one.querySelector("button")!); });
    expect(one.textContent).toContain("Surface texture loading cancelled");
    expect(two.querySelector("button")?.textContent).toBe("Cancel");
    expect(one.querySelector("button")?.textContent).toBe("Retry");
    expect(document.activeElement).toBe(cancel);
    const stale = latest.get("one")!;
    act(() => { fireEvent.click(one.querySelector("button")!); });
    const current = latest.get("one")!;
    expect(current).not.toBe(stale);
    act(() => retryWorldCancelledTextures(stale));
    expect(latest.get("one")).toBe(current);
    expect(latest.get("one")!.get("mesh")!.geometry).toBe(geometry);
    expect(document.activeElement).toBe(cancel);
    if (moveFocus) after.focus();
    await act(async () => { finish({ width: 1, height: 1, close: () => {} } as ImageBitmap); await held; });
    expect(document.activeElement).toBe(moveFocus ? after : before);
    expect((latest.get("one")!.get("mesh")!.appearance!.materials[0] as unknown as { map: unknown }).map).toBeTruthy();
    expect((latest.get("two")!.get("mesh")!.appearance!.materials[0] as unknown as { map: unknown }).map).toBeTruthy();
    expect(one.querySelector("[data-surface-pending]")?.getAttribute("data-surface-pending")).toBe("0");
    expect(createImageBitmap).toHaveBeenCalledTimes(1);
  } finally { finish({ width: 1, height: 1, close: () => {} } as ImageBitmap); disposeShellI18nInstance(locale); }
});


test("a retry after retirement ignores the late old decode", async () => {
  vi.useFakeTimers();
  const replies: ((image: ImageBitmap) => void)[] = [];
  vi.stubGlobal("createImageBitmap", vi.fn(() => new Promise<ImageBitmap>(resolve => replies.push(resolve))));
  const meshes = [{ id: "second-image", image: { mime: "image/png", base64: "AQAA" } }, { id: "mesh", data: { positions: [0,0,0,1,0,0,0,1,0], normals: [], indices: [0,1,2], uvs: [0,0,1,0,0,1] }, material: { baseColorTexture: "second-image" } }];
  let latest!: ReturnType<typeof useWorldMeshVisuals>;
  function Probe() { const visuals = useWorldMeshVisuals(meshes, 0); latest = visuals; return <WorldSurfaceStatusPane visuals={visuals} locale="de" onRetry={() => retryWorldCancelledTextures(visuals)} />; }
  const locale = createShellI18nInstance("de");
  try {
    const view = render(<UiI18nProvider instance={locale}><Probe /></UiI18nProvider>);
    act(() => { fireEvent.click(view.getByRole("button", { name: "Abbrechen" })); });
    await act(async () => { await vi.advanceTimersByTimeAsync(500); });
    act(() => { fireEvent.click(view.getByRole("button", { name: "Erneut versuchen" })); });
    expect(replies).toHaveLength(2);
    const oldClose = vi.fn(), old = { width: 1, height: 1, close: oldClose } as unknown as ImageBitmap;
    const fresh = { width: 2, height: 2, close: () => {} } as unknown as ImageBitmap;
    await act(async () => { replies[0]!(old); replies[1]!(fresh); await Promise.resolve(); await Promise.resolve(); });
    expect(oldClose).toHaveBeenCalledOnce();
    const material = latest.get("mesh")!.appearance!.materials[0] as unknown as { map: { image: unknown } };
    expect(material.map.image).toBe(fresh);
  } finally { disposeShellI18nInstance(locale); }
});


test("a queued retry cannot replace a newer barrier candidate", () => {
  vi.useFakeTimers();
  const old = { state: fixture.barrier.old }, replacement = { state: fixture.barrier.replacement };
  const pending = new Map([[fixture.barrier.id, old]]);
  const barrier = createComponentVisualBarrierV1(new Map([[fixture.barrier.id, old]]));
  barrier.replace(fixture.barrier.id, replacement);
  expect(worldTextureRetryMatchesV1(pending, fixture.barrier.id, barrier.original(fixture.barrier.id))).toBe(true);
  expect(barrier.ready()).toBe(true);
  const held = barrier.take().get(fixture.barrier.id);
  expect(held).toBe(replacement);
  expect(worldTextureRetryMatchesV1(pending, fixture.barrier.id, held)).toBe(false);
  expect(pending.size).toBe(0);
});


test("mesh visuals retain textures in their own viewport", async () => {
  vi.useFakeTimers();
  const store = createWorldImageStore(async () => document.createElement("canvas"), sweep => sweep());
  const first = store.forViewport(), second = store.forViewport();
  const meshes = [{ id: fixture.image, image: { mime: fixture.mime, base64: fixture.base64 } }, { id: "mesh", data: { positions: [0,0,0,1,0,0,0,1,0], normals: [], indices: [0,1,2], uvs: [0,0,1,0,0,1] }, material: { baseColorTexture: fixture.image } }];
  const visuals: ReturnType<typeof useWorldMeshVisuals>[] = [];
  function Probe({ viewport }: { viewport: typeof first }) {
    visuals.push(useWorldMeshVisuals(meshes, 0, viewport));
    return null;
  }
  const view = render(<><Probe viewport={first} /><Probe viewport={second} /></>);
  await act(async () => { await vi.runAllTimersAsync(); });
  const textures = visuals.map(rows => (rows.get("mesh")!.appearance!.materials[0] as unknown as { map: import("three").Texture }).map);
  expect(textures[0]).toBeTruthy();
  expect(textures[0]).not.toBe(textures[1]);
  expect(textures[0]!.source).toBe(textures[1]!.source);
  const disposedFirst = vi.fn(), disposedSecond = vi.fn();
  textures[0]!.addEventListener("dispose", disposedFirst);
  textures[1]!.addEventListener("dispose", disposedSecond);
  first.retireGpu();
  expect(disposedFirst).toHaveBeenCalledOnce();
  expect(disposedSecond).not.toHaveBeenCalled();
  view.unmount();
});
