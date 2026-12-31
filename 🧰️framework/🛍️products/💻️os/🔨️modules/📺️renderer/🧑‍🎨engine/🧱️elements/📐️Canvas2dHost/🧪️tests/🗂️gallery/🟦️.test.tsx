/** 🗂️ The live Canvas2d host exposes its explicit gallery as scoped native photo controls. */
import { canvas2dLayerRecords, canvas2dManifestPicture, type Canvas2dLayerRecord } from "@semio-tech/framework";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import userEvent from "@testing-library/user-event";
import Ajv from "ajv";
import { DatabaseSync } from "node:sqlite";
import { createElement } from "react";
import { Canvas2dHost } from "../../🟦️.tsx";
import { CanvasGalleryV1, canvasGalleryV1 } from "../../🗂️gallery/🟦️.tsx";
import { afterEach, expect, it, vi } from "vitest";
import fixture from "./🔣️.json" with { type: "json" };
import schema from "./🔣️.schema.json" with { type: "json" };
import { canvasInputSessions, settle } from "../../🔮️oracles/🖱️mounted-input/🟦️.tsx";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });

function mount(layersJson: string) {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  canvasInputSessions().length = 0;
  const actions: unknown[] = [];
  const view = render(createElement(Canvas2dHost, { node: { type: "componentScene", surfaceId: "plan", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson } }, onAction: (action: unknown) => { actions.push(action); } } as never));
  const host = view.container.querySelector<HTMLElement>("[data-drawing-surface]")!;
  const canvas = view.container.querySelector<HTMLCanvasElement>("canvas");
  return { host, canvas, actions };
}

it("mounts a chunked gallery and sends each native activation once", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const cards = [{ kind: "meta", gallery: fixture.label }, ...fixture.cards];
  const manifest = [{ id: "cards", content: "cards", records: cards.length }, { id: "previews", content: "previews", records: fixture.previews.length }];
  const contents = new Map<string, unknown>([["cards", cards], ["previews", fixture.previews]]);
  const picture = canvas2dManifestPicture(manifest, contents, new Map<string, readonly Canvas2dLayerRecord[]>());
  expect(canvas2dLayerRecords(picture.layersJson)).toHaveLength(cards.length + fixture.previews.length);
  const { host, actions } = mount(picture.layersJson);
  expect(host.querySelector("canvas")).toBeNull();
  expect(canvasInputSessions()).toHaveLength(0);
  const region = host.querySelector<HTMLElement>('section[aria-label]');
  expect(region?.getAttribute("aria-label")).toBe(fixture.label);
  const buttons = [...region!.querySelectorAll<HTMLButtonElement>("li > button:first-child")];
  using oracle = new DatabaseSync(":memory:");
  const expected = oracle.prepare("select ? || case when ? = '' then '' else ' ' || ? end as name");
  const names = fixture.cards.map(card => {
    const badge = "badge" in card && typeof card.badge === "string" ? card.badge : "";
    return (expected.get(card.label, badge, badge) as { name: string }).name;
  });
  expect(buttons.map(button => button.getAttribute("aria-label"))).toEqual(names);
  expect(buttons[0]!.getAttribute("aria-current")).toBe("true");
  expect(buttons[0]!.querySelector("img")?.getAttribute("src")).toBe(fixture.previews[0]!.dataUrl);
  expect(buttons[1]!.querySelector("img")).toBeNull();
  buttons[0]!.focus();
  fireEvent.keyDown(buttons[0]!, { key: "ArrowRight" });
  expect(document.activeElement).toBe(buttons[1]);
  fireEvent.pointerDown(buttons[1]!);
  expect(document.activeElement).toBe(buttons[1]);
  fireEvent.keyDown(buttons[1]!, { key: "Enter" });
  fireEvent.keyUp(buttons[1]!, { key: "Enter" });
  await settle();
  expect(actions).toEqual([{ controllerId: "owner", action: "setFrameCursor", args: { streamId: "stream", frameIndex: 10, windowId: "plan", surfaceId: "plan" } }]);
  fireEvent.keyDown(buttons[0]!, { key: " " });
  fireEvent.keyUp(buttons[0]!, { key: " " });
  fireEvent.click(buttons[0]!);
  await settle();
  expect(actions).toHaveLength(2);
  expect(actions[1]).toMatchObject({ action: "setFrameCursor", args: { streamId: "stream", frameIndex: 3, windowId: "plan", surfaceId: "plan" } });
});

it("runs a card action without opening it and retains focus and scroll on update", async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const node = (cards: unknown[]) => ({ type: "componentScene", surfaceId: "plan", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: JSON.stringify([{ kind: "meta", gallery: fixture.label }, ...cards]) } });
  const actions: unknown[] = [];
  const onAction = (action: unknown) => { actions.push(action); };
  const view = render(createElement(Canvas2dHost, { node: node(fixture.cards), onAction } as never));
  const region = view.container.querySelector<HTMLElement>('section[aria-label]')!;
  const quick = region.querySelector<HTMLButtonElement>('button[aria-label="Exclude First photo"]')!;
  const user = userEvent.setup();
  expect(quick).toBeTruthy();
  expect(quick.closest("button button")).toBeNull();
  region.scrollTop = 72;
  await user.pointer([{ keys: "[TouchA>]", target: quick }, { keys: "[/TouchA]" }]);
  await settle();
  expect(actions).toEqual([{ controllerId: "owner", action: "togglePhoto", args: { streamId: "stream", assetId: "first", windowId: "plan", surfaceId: "plan" } }]);
  quick.focus();
  const updated = [{ ...fixture.cards[0], badge: "Excluded", quickAction: { ...fixture.cards[0].quickAction, label: "Include" } }, fixture.cards[1]];
  view.rerender(createElement(Canvas2dHost, { node: node(updated), onAction } as never));
  const included = region.querySelector<HTMLButtonElement>('button[aria-label="Include First photo"]')!;
  expect(included).toBe(quick);
  expect(document.activeElement).toBe(included);
  expect(region.scrollTop).toBe(72);
  await user.keyboard("{Enter} ");
  await settle();
  expect(actions).toHaveLength(3);
  expect(actions[1]).toMatchObject({ action: "togglePhoto", args: { streamId: "stream", assetId: "first" } });
  expect(actions[2]).toMatchObject({ action: "togglePhoto", args: { streamId: "stream", assetId: "first" } });
});

it("keeps ordinary canvas scenes on the canvas", () => {
  const { host, canvas } = mount(JSON.stringify(fixture.ordinary));
  expect(host.querySelector('section[aria-label]')).toBeNull();
  expect(canvas?.isConnected).toBe(true);
});

it("ignores malformed quick actions without losing their photo", () => {
  for (const quickAction of [null, {}, { label: "Include", action: "togglePhoto", args: [] }, { label: "", action: "togglePhoto", args: {} }]) {
    const gallery = canvasGalleryV1([{ kind: "meta", gallery: fixture.label }, { ...fixture.cards[0], quickAction }]);
    expect(gallery?.items).toHaveLength(1);
    expect(gallery?.items[0]?.quickAction).toBeUndefined();
  }
});

it("mounts inline records and restores focus only after a focused gallery leaves", () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
  const node = (layers: unknown[]) => ({ type: "componentScene", surfaceId: "plan", controllerId: "owner", componentKind: "canvas-2d", canvas2d: { cameraX: 0, cameraY: 0, zoom: 1, layersJson: JSON.stringify(layers) } });
  const layers = [{ kind: "meta", gallery: fixture.label }, ...fixture.cards];
  const view = render(createElement(Canvas2dHost, { node: node(layers), onAction: () => {} } as never));
  const host = view.container.querySelector<HTMLElement>('[data-drawing-surface]')!;
  const selected = host.querySelector<HTMLButtonElement>('button[aria-current="true"]')!;
  selected.focus(); fireEvent.keyDown(selected, { key: "Enter" });
  view.rerender(createElement(Canvas2dHost, { node: node(fixture.ordinary), onAction: () => {} } as never));
  expect(document.activeElement).toBe(host);
  view.rerender(createElement(Canvas2dHost, { node: node(layers), onAction: () => {} } as never));
  const button = host.querySelector<HTMLButtonElement>('button[aria-current="true"]')!;
  const outside = document.createElement("button"); document.body.append(outside);
  try {
    button.focus(); fireEvent.keyDown(button, { key: "Enter" }); outside.focus();
    view.rerender(createElement(Canvas2dHost, { node: node(fixture.ordinary), onAction: () => {} } as never));
    expect(document.activeElement).toBe(outside);
  } finally { outside.remove(); }
});

it("keeps gallery cards as adjacent shared-border cells with actionable buttons", () => {
  const gallery = canvasGalleryV1([{ kind: "meta", gallery: fixture.label }, ...fixture.cards, ...fixture.previews])!;
  const run = vi.fn();
  const view = render(createElement(CanvasGalleryV1, { gallery, run }));
  const list = view.getByRole("list");
  expect(list.hasAttribute("data-shared-border-frame")).toBe(true);
  expect([...list.children].every(row => row.hasAttribute("data-shared-border-cell"))).toBe(true);
  const button = list.querySelector<HTMLButtonElement>("button")!;
  button.focus();
  expect(document.activeElement).toBe(button);
  fireEvent.click(button);
  expect(run).toHaveBeenCalledTimes(1);
});
