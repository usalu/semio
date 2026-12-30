import * as React from "react";
import { act, cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { Texture } from "three";
import rows from "./world-reference-texture-dec28.json";
import picking from "./world-reference-picking-dec28.json";
import statusCases from "./world-reference-status-dec28.json";
import hoverCases from "./world-reference-hover-dec28.json";
import { createWorldReferenceHitV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️reference-hit/🟦️.ts";
import { useWorldReferenceTextureStatus, WorldReferenceTextureStatus, WorldReferenceImageStatus } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️reference-status/🟦️.tsx";
import { WorldReferenceLayer } from "../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🖼️reference/🟦️.tsx";

const controls = vi.hoisted(() => ({ load: vi.fn(), invalidate: vi.fn() }));
vi.mock("@semio-tech/ui-react", async () => ({ reactHostPort: await import("react"), referenceMediaPort: { loadReferenceTexture: controls.load }, UnifiedGumball: () => null, gumballConfigVisible: () => false, gumballHandleKindToTransformMode: () => "translate" }));
vi.mock("../../../../../../../🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🔌️adapters/🟦️.ts", async () => ({ ...await import("three"), useThree: (select: (state: object) => unknown) => select({ invalidate: controls.invalidate }) }));
vi.mock("react/jsx-runtime", async original => {
  const jsx = await original<typeof import("react/jsx-runtime")>();
  const wrap = (create: typeof jsx.jsx) => (type: unknown, props: Record<string, unknown>, key?: string) =>
    typeof type === "string" && ["group", "mesh", "lineSegments", "planeGeometry", "meshBasicMaterial", "lineBasicMaterial"].includes(type)
      ? create("div", { children: props.children, "data-texture": (props.map as Texture | undefined)?.name,
        "data-pickable": typeof props.onPointerDown === "function" && props.raycast === undefined ? "" : undefined,
        onClick: typeof props.onPointerDown === "function" && props.raycast === undefined ? props.onPointerDown : undefined,
        onPointerOver: props.onPointerOver, onPointerOut: props.onPointerOut }, key)
      : create(type, props, key);
  return { ...jsx, jsx: wrap(jsx.jsx), jsxs: wrap(jsx.jsxs) };
});
vi.mock("react/jsx-dev-runtime", async original => {
  const jsx = await original<typeof import("react/jsx-dev-runtime")>();
  return { ...jsx, jsxDEV: (type: unknown, props: Record<string, unknown>, key?: string, ...rest: unknown[]) =>
    typeof type === "string" && ["group", "mesh", "lineSegments", "planeGeometry", "meshBasicMaterial", "lineBasicMaterial"].includes(type)
      ? jsx.jsxDEV("div", { children: props.children, "data-texture": (props.map as Texture | undefined)?.name,
        "data-pickable": typeof props.onPointerDown === "function" && props.raycast === undefined ? "" : undefined,
        onClick: typeof props.onPointerDown === "function" && props.raycast === undefined ? props.onPointerDown : undefined,
        onPointerOver: props.onPointerOver, onPointerOut: props.onPointerOut }, key, ...rest)
      : jsx.jsxDEV(type, props, key, ...rest) };
});
afterEach(() => { cleanup(); controls.load.mockReset(); });

function pendingTexture(name: string) {
  const texture = new Texture();
  texture.name = name;
  const disposed = vi.fn();
  texture.addEventListener("dispose", disposed);
  let resolve!: (value: { width: number; height: number; texture: Texture }) => void, reject!: (error: Error) => void;
  const promise = new Promise((ok, no) => { resolve = ok; reject = no; });
  return { disposed, promise, resolve: () => resolve({ width: 10, height: 5, texture }), reject: () => reject(new Error("load failed")) };
}

for (const row of rows) it(row.name, async () => {
  const first = pendingTexture("first"), replacement = pendingTexture("replacement"), activity = vi.fn();
  controls.load.mockImplementation(({ url }: { url: string }) => url === "first.png" ? first.promise : replacement.promise);
  const scene = (url: string) => React.createElement(WorldReferenceLayer, { onTextureActivity: activity, references: [{ id: "reference", source: { mediaKind: "image", url }, origin: [0, 0, 0] }] });
  const result = render(scene("first.png"));
  const firstSignal: AbortSignal = controls.load.mock.calls[0]?.[1];
  expect(firstSignal?.aborted).toBe(false);
  const rendered = () => [...result.container.querySelectorAll("[data-texture]")].map(node => node.getAttribute("data-texture"));
  if (row.takeFirst) {
    await act(async () => first.resolve());
    expect(rendered()).toEqual(["first"]);
  }
  result.rerender(scene("replacement.png"));
  expect(firstSignal.aborted).toBe(true);
  const replacementSignal: AbortSignal = controls.load.mock.calls[1]?.[1];
  expect(replacementSignal?.aborted).toBe(false);
  expect(rendered()).toEqual([]);
  if (!row.takeFirst) await act(async () => first.resolve());
  expect(first.disposed).toHaveBeenCalledTimes(1);
  await act(async () => row.settle === "resolve" ? replacement.resolve() : replacement.reject());
  expect(rendered()).toEqual(row.replacement ? ["replacement"] : []);
  const states = () => activity.mock.calls.map(([id, value]) => [id, value?.kind ?? null]);
  expect(states()).toEqual([["reference", "loading"], ["reference", null], ["reference", "loading"], ["reference", row.replacement ? null : "failed"]]);
  result.unmount();
  expect(replacementSignal.aborted).toBe(true);
  expect(states().at(-1)?.[1]).toBeNull();
  expect(replacement.disposed).toHaveBeenCalledTimes(row.replacement ? 1 : 0);
});

for (const row of picking) it(row.name, async () => {
  const image = pendingTexture("photo"), selected = vi.fn();
  controls.load.mockReturnValue(image.promise);
  const { locked, pickWhenLocked, hidden } = row;
  const result = render(React.createElement(WorldReferenceLayer, { onSelect: selected, references: [
    { id: "kept-photo", source: { mediaKind: "image", url: "photo.png" }, origin: [0, 0, 0], locked, pickWhenLocked, hidden },
  ] }));
  await act(async () => image.resolve());
  const hit = result.container.querySelector("[data-pickable]");
  if (hit) fireEvent.click(hit, { button: 0 });
  expect(Boolean(hit)).toBe(row.expected);
  expect(selected).toHaveBeenCalledTimes(row.expected ? 1 : 0);
  if (row.expected) expect(selected).toHaveBeenCalledWith("kept-photo", { shiftKey: false, ctrlKey: false, metaKey: false });
});

for (const row of statusCases) it("announces photo failure in " + row.locale + " with count " + row.failed, () => {
  const activities = Array.from({ length: row.failed }, () => ({ kind: "failed" as const, action: () => {} }));
  const view = render(React.createElement(WorldReferenceImageStatus, { locale: row.locale, activities, glassClass: "glass" }));
  const status = view.getByRole("status");
  expect(status.textContent?.startsWith(row.text)).toBe(true);
  expect(status.getAttribute("aria-live")).toBe("polite");
  expect(status.classList.contains("glass")).toBe(row.failed > 0);
});

it("retries only the failed texture and clears its previous notice", async () => {
  const damaged = pendingTexture("damaged"), restored = pendingTexture("restored"), companion = pendingTexture("companion"), activity = vi.fn();
  const next = [damaged, restored];
  controls.load.mockImplementation(({ url }: { url: string }) => url === "companion.png" ? companion.promise : next.shift()!.promise);
  const view = render(React.createElement(WorldReferenceLayer, { onTextureActivity: activity, references: [
    { id: "retry", source: { mediaKind: "image", url: "retry.png" }, origin: [0, 0, 0] },
    { id: "companion", source: { mediaKind: "image", url: "companion.png" }, origin: [0, 0, 0] },
  ] }));
  await act(async () => { damaged.reject(); companion.resolve(); });
  const failed = activity.mock.calls.find(([id, state]) => id === "retry" && state?.kind === "failed")?.[1];
  expect(typeof failed?.action).toBe("function");
  await act(async () => failed.action());
  expect(controls.load.mock.calls.map(([source]) => source.url)).toEqual(["retry.png", "companion.png", "retry.png"]);
  await act(async () => restored.resolve());
  expect([...view.container.querySelectorAll("[data-texture]")].map(node => node.getAttribute("data-texture"))).toEqual(["restored", "companion"]);
});

it("offers the localized retry as a keyboard-reachable button", () => {
  const retry = vi.fn();
  const view = render(React.createElement(WorldReferenceImageStatus, { locale: "de-CH", activities: [{ kind: "failed", action: retry }], glassClass: "glass" }));
  const button = view.getByRole("button", { name: "Referenzbilder erneut laden" });
  button.focus();
  expect(document.activeElement).toBe(button);
  fireEvent.click(button);
  expect(retry).toHaveBeenCalledOnce();
});

it("cancels the current texture and resumes without publishing a retired result", async () => {
  const started = pendingTexture("started"), resumed = pendingTexture("resumed"), activity = vi.fn();
  controls.load.mockReturnValueOnce(started.promise).mockReturnValueOnce(resumed.promise);
  const view = render(React.createElement(WorldReferenceLayer, { onTextureActivity: activity, references: [
    { id: "cancel-expand", source: { mediaKind: "image", url: "slow.png" }, origin: [0, 0, 0] },
  ] }));
  const current = () => activity.mock.calls.at(-1)?.[1];
  expect(current()?.kind).toBe("loading");
  await act(async () => current().action());
  expect(current()?.kind).toBe("stopped");
  expect(controls.load.mock.calls[0]?.[1].aborted).toBe(true);
  await act(async () => started.resolve());
  expect(started.disposed).toHaveBeenCalledOnce();
  expect(view.container.querySelector("[data-texture]")).toBeNull();
  await act(async () => current().action());
  expect(current()?.kind).toBe("loading");
  await act(async () => resumed.resolve());
  expect(current()).toBeNull();
  expect(view.container.querySelector("[data-texture]")?.getAttribute("data-texture")).toBe("resumed");
});

it("offers distinct localized cancel and resume actions", () => {
  const cancel = vi.fn(), resume = vi.fn();
  const view = render(React.createElement(WorldReferenceImageStatus, { locale: "en-US", activities: [
    { kind: "loading", action: cancel }, { kind: "stopped", action: resume },
  ], glassClass: "glass" }));
  fireEvent.click(view.getByRole("button", { name: "Cancel reference images" }));
  fireEvent.click(view.getByRole("button", { name: "Resume reference images" }));
  expect(cancel).toHaveBeenCalledOnce();
  expect(resume).toHaveBeenCalledOnce();
});

for (const row of hoverCases) it(row.name, async () => {
  const image = pendingTexture("hover"), hover = vi.fn();
  controls.load.mockReturnValue(image.promise);
  const scene = (hidden = false, pickWhenLocked = true) => React.createElement(WorldReferenceLayer, { onHover: hover, references: [
    { id: "photo", source: { mediaKind: "image", url: "photo.png" }, origin: [0, 0, 0], locked: true, pickWhenLocked, hidden },
  ] });
  const view = render(scene());
  await act(async () => image.resolve());
  const hit = view.container.querySelector("[data-pickable]")!;
  fireEvent.pointerOver(hit);
  const owner = hover.mock.calls[0]?.[1];
  expect(hover.mock.calls[0]?.[0]).toBe("photo");
  expect(owner).toBeTypeOf("object");
  if (row.clear === "out") fireEvent.pointerOut(hit);
  else if (row.clear === "hidden") view.rerender(scene(true));
  else if (row.clear === "locked") view.rerender(scene(false, false));
  else view.unmount();
  expect(hover.mock.calls.at(-1)).toEqual([null, owner]);
});

it("publishes a hit on its surface and clears it on source replacement", async () => {
  const first = pendingTexture("first"), second = pendingTexture("second"), notifications: (string | null)[] = [];
  controls.load.mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
  const surface = document.createElement("div");
  const hit = createWorldReferenceHitV1(() => surface, id => notifications.push(id));
  const scene = (url: string) => React.createElement(WorldReferenceLayer, { onHover: hit.onHover, references: [
    { id: "photo", source: { mediaKind: "image", url }, origin: [0, 0, 0], locked: true, pickWhenLocked: true },
  ] });
  const view = render(scene("first.png"));
  await act(async () => first.resolve());
  fireEvent.pointerOver(view.container.querySelector("[data-pickable]")!);
  expect(surface.getAttribute("data-viewport-reference-hit")).toBe("photo");
  view.rerender(scene("second.png"));
  expect(surface.hasAttribute("data-viewport-reference-hit")).toBe(false);
  await act(async () => second.resolve());
  fireEvent.pointerOver(view.container.querySelector("[data-pickable]")!);
  expect(surface.getAttribute("data-viewport-reference-hit")).toBe("photo");
  view.unmount();
  expect(surface.hasAttribute("data-viewport-reference-hit")).toBe(false);
  expect(notifications).toEqual(["photo", null, "photo", null]);
});

it("keeps the mounted plane key independent of its inline media bytes", () => {
  const view = WorldReferenceLayer({ references: [
    { id: "inline-image", source: { mediaKind: "image", url: "data:image/png;base64," + "AAAA".repeat(4096) }, origin: [0, 0, 0] },
  ] }) as React.ReactElement<{ children: React.ReactElement[] }>;
  expect(view.props.children[0]?.key).toBe("inline-image");
});

import mounted from "./world-reference-mounted-dec29.json";

it("mounts independent reference controls and retires replaced loads", async () => {
  const first = pendingTexture("first"), second = pendingTexture("second"), resumed = pendingTexture("resumed"), other = pendingTexture("other");
  controls.load.mockReturnValueOnce(first.promise).mockReturnValueOnce(other.promise).mockReturnValueOnce(second.promise).mockReturnValueOnce(resumed.promise);
  function View({ url, scope }: { url: string; scope: string }) {
    const references = [{ id: mounted.id, url }, { id: "other", url: mounted.companion }];
    const status = useWorldReferenceTextureStatus(references, scope);
    return <><WorldReferenceLayer key={scope} references={references.map(r => ({ id: r.id, source: { mediaKind: "image" as const, url: r.url }, origin: [0, 0, 0] as [number, number, number] }))} onTextureActivity={status.report} /><WorldReferenceTextureStatus locale="en" activities={status.activities} /></>;
  }
  const view = render(<View url={mounted.first} scope="viewport-a" />);
  expect(view.getAllByText(mounted.loading)).toHaveLength(2);
  fireEvent.click(view.getByRole("button", { name: `${mounted.cancel}: ${mounted.id}` }));
  expect(controls.load.mock.calls[0][1].aborted).toBe(true);
  expect(controls.load.mock.calls[1][1].aborted).toBe(false);
  expect(view.getByText(mounted.stopped)).toBeTruthy();
  view.rerender(<View url={mounted.replacement} scope="viewport-a" />);
  expect(view.queryByText(mounted.stopped)).toBeNull();
  await act(async () => first.resolve());
  expect(first.disposed).toHaveBeenCalledOnce();
  await act(async () => second.reject());
  expect(view.getByText(mounted.failed)).toBeTruthy();
  fireEvent.click(view.getByRole("button", { name: `${mounted.retry}: ${mounted.id}` }));
  expect(view.queryByText(mounted.failed)).toBeNull();
  await act(async () => resumed.resolve());
  expect(view.container.querySelector('[data-texture="resumed"]')).toBeTruthy();
  expect(view.getAllByText(mounted.loading)).toHaveLength(1);
});


it("ignores retired viewport and replaced-source notifications", () => {
  const reports: Array<ReturnType<typeof useWorldReferenceTextureStatus>["report"]> = [];
  const action = vi.fn();
  function View({ scope, url, hidden = false }: { scope: string; url: string; hidden?: boolean }) {
    const status = useWorldReferenceTextureStatus([{ id: mounted.id, url, hidden }], scope);
    reports.push(status.report);
    return <WorldReferenceTextureStatus locale="de-CH" activities={status.activities} />;
  }
  const view = render(<View scope="a" url={mounted.first} />);
  const first = reports.at(-1)!;
  act(() => first(mounted.id, { kind: "failed", action }, { mediaKind: "image", url: mounted.first }));
  expect(view.getByRole("button", { name: "Referenzbild erneut laden: photo" })).toBeTruthy();
  view.rerender(<View scope="a" url={mounted.replacement} />);
  expect(view.queryByRole("button")).toBeNull();
  act(() => first(mounted.id, { kind: "failed", action }, { mediaKind: "image", url: mounted.first }));
  expect(view.queryByRole("button")).toBeNull();
  view.rerender(<View scope="b" url={mounted.first} />);
  act(() => first(mounted.id, { kind: "loading", action }, { mediaKind: "image", url: mounted.first }));
  expect(view.queryByRole("button")).toBeNull();
  const second = reports.at(-1)!;
  act(() => second(mounted.id, { kind: "loading", action }, { mediaKind: "image", url: mounted.first }));
  expect(view.getByRole("button", { name: "Laden des Referenzbilds abbrechen: photo" })).toBeTruthy();
  view.rerender(<View scope="b" url={mounted.first} hidden />);
  expect(view.queryByRole("button")).toBeNull();
  view.rerender(<View scope="b" url={mounted.first} />);
  expect(view.queryByRole("button")).toBeNull();
});
