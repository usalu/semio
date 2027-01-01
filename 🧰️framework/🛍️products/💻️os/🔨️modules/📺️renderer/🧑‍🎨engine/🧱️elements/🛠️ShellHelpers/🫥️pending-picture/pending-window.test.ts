import * as React from "react";
import { DatabaseSync } from "node:sqlite";
import runtimeFixture from "./🧪️tests/runtime-owner.json";
import { act, render, fireEvent, within, cleanup } from "@testing-library/react";
import { expect, test, vi } from "vitest";
const decode = vi.hoisted(() => vi.fn());
vi.mock("./🟦️.ts", async (original) => ({ ...await original<typeof import("./🟦️.ts")>(), decodePendingPictureV1: decode }));
import { createPendingPicturesV1 } from "./🟦️.ts";
import { showPendingImportV1, PendingPictureV1, usePendingPicturesV1 } from "./🟦️.tsx";

test("closes a thumbnail decoded after the owning transfer is dropped", async () => {
  const pending = Promise.withResolvers<{ image: ImageBitmap; width: number; height: number }>();
  decode.mockReturnValueOnce(pending.promise);
  const close = vi.fn();
  const entry = showPendingImportV1({ shell: {}, owner: { plugin: "raster", app: "raster", instance: 1, window: "canvas" }, name: "photo.png", file: new File([], "photo.png", { type: "image/png" }), current: () => true, cancel: () => {} });
  entry.drop();
  pending.resolve({ image: { close } as unknown as ImageBitmap, width: 10, height: 10 });
  await pending.promise;
  await Promise.resolve();
  expect(close).toHaveBeenCalledOnce();
});

test.each([["en", "Cancel import"], ["de", "Import abbrechen"]])("labels and cancels only the owning window in %s", (locale, label) => {
  const shell = {}, owner = { plugin: "raster", app: "raster", instance: 1, window: "one" }, other = { ...owner, window: "two" };
  const cancel = vi.fn(), otherCancel = vi.fn();
  const a = showPendingImportV1({ shell, owner, name: "one.png", current: () => true, cancel });
  const b = showPendingImportV1({ shell, owner: other, name: "two.png", current: () => true, cancel: otherCancel });
  const view = render(React.createElement(PendingPictureV1, { shell, owner, locale }));
  const chip = view.container.querySelector("[data-paint2d-pending-import]")!;
  expect(chip).not.toBeNull();
  fireEvent.click(within(chip as HTMLElement).getByRole("button", { name: label + " · one.png" }));
  expect(cancel).toHaveBeenCalledOnce(); expect(otherCancel).not.toHaveBeenCalled();
  a.drop(); b.drop(); cleanup();
});

test("removes a stale slot without cancelling its retired owner", () => {
  const shell = {}, owner = { plugin: "raster", app: "raster", instance: 1, window: "one" }, other = { ...owner, window: "two" };
  let current = true; const abort = vi.fn(), otherAbort = vi.fn();
  const original = showPendingImportV1({ shell, owner, name: "old.png", current: () => current, cancel: abort });
  const second = showPendingImportV1({ shell, owner: other, name: "new.png", current: () => true, cancel: otherAbort });
  const view = render(React.createElement(PendingPictureV1, { shell, owner, locale: "en" }));
  current = false;
  const chip = view.container.querySelector("[data-paint2d-pending-import]")!;
  const button = within(chip as HTMLElement).getByRole("button", { name: "Cancel import · old.png" });
  fireEvent.click(button); fireEvent.click(button);
  expect(abort).not.toHaveBeenCalled(); expect(otherAbort).not.toHaveBeenCalled();
  original.drop(); second.drop(); cleanup();
});


test("the decode receives exact slot and owner custody",async()=>{
 decode.mockClear();decode.mockResolvedValue(undefined);
 const shell={},owner={plugin:"raster",app:"raster",instance:1,window:"canvas"},file=new File([],"a.png",{type:"image/png"});
 let current=true;
 const first=showPendingImportV1({shell,owner,name:"first",file,current:()=>current,cancel:()=>{}});
 const firstCurrent=decode.mock.calls[0]![1] as ()=>boolean;expect(firstCurrent()).toBe(true);
 const second=showPendingImportV1({shell,owner,name:"second",file,current:()=>current,cancel:()=>{}});
 const secondCurrent=decode.mock.calls[1]![1] as ()=>boolean;expect(firstCurrent()).toBe(true);expect(secondCurrent()).toBe(true);
 first.drop();expect(firstCurrent()).toBe(false);expect(secondCurrent()).toBe(true);
 current=false;expect(secondCurrent()).toBe(false);second.drop();await Promise.resolve();
});

test("an import stops decoding once its displayed document changes", () => {
  const store = createPendingPicturesV1();
  const hideFirst = store.see("owner", "first");
  const pending = store.begin({ owner: "owner", name: "first.png", width: 0, height: 0, image: null, current: () => true, cancel: () => {} });
  expect(pending.current()).toBe(true);
  const hideSecond = store.see("owner", "second");
  hideFirst();
  expect(pending.current()).toBe(false);
  expect(store.visible("owner")).toEqual([]);
  pending.drop();
  hideSecond();
});


test("an import cannot appear in another runtime with the same painted document id", () => {
  const shell = {}, owner = runtimeFixture.owner, cancel = vi.fn();
  const active = { shell, owner, document: runtimeFixture.active };
  const other = { shell, owner, document: runtimeFixture.other };
  const label = `Cancel import · ${runtimeFixture.filename}`;
  function Surface({ target }: { target: typeof active }) {
    const pictures = usePendingPicturesV1(target, runtimeFixture.painted);
    return React.createElement("output", { "data-testid": "picture-count" }, pictures.length);
  }
  const body = (target: typeof active) => React.createElement(React.Fragment, null,
    React.createElement(Surface, { target }),
    React.createElement(PendingPictureV1, { ...target, locale: "en" }),
  );
  using oracle = new DatabaseSync(":memory:");
  const count = oracle.prepare("select count(*) as visible from (select ? as arrival) where arrival = ?");
  const visibleFor = (document: string) => String(count.get(active.document, document)?.visible);
  const view = render(body(other));
  let transfer!: ReturnType<typeof showPendingImportV1>;
  try {
    act(() => { transfer = showPendingImportV1({ ...active, name: runtimeFixture.filename, current: () => true, cancel }); });
    expect(view.getByTestId("picture-count").textContent).toBe(visibleFor(other.document));
    expect(view.queryByRole("button", { name: label })).toBeNull();
    view.rerender(body(active));
    expect(view.getByTestId("picture-count").textContent).toBe(visibleFor(active.document));
    fireEvent.click(view.getByRole("button", { name: label }));
    expect(cancel).toHaveBeenCalledOnce();
  } finally { transfer?.drop(); cleanup(); }
});

test("the pending import remains visible until the last view of its document unmounts", () => {
  const store = createPendingPicturesV1(), owner = "owner";
  const firstView = store.see(owner, runtimeFixture.active);
  const secondView = store.see(owner, runtimeFixture.active);
  const transfer = store.begin({ owner, name: runtimeFixture.filename, current: () => true, width: 0, height: 0, image: null, cancel: () => {} });
  secondView();
  expect(transfer.current()).toBe(true);
  expect(store.visible(owner)).toHaveLength(1);
  firstView();
  expect(transfer.current()).toBe(false);
  expect(store.visible(owner)).toEqual([]);
  transfer.drop();
});

test("an import does not cross a drawing change within the same runtime", () => {
  const target = { shell: {}, owner: runtimeFixture.owner, document: runtimeFixture.active };
  function Surface({ documentId }: { documentId: string }) {
    const pictures = usePendingPicturesV1(target, documentId);
    return React.createElement("output", { "data-testid": "picture-count" }, pictures.length);
  }
  const view = render(React.createElement(Surface, { documentId: runtimeFixture.painted }));
  let transfer!: ReturnType<typeof showPendingImportV1>;
  try {
    act(() => { transfer = showPendingImportV1({ ...target, name: runtimeFixture.filename, current: () => true, cancel: () => {} }); });
    expect(view.getByTestId("picture-count").textContent).toBe("1");
    view.rerender(React.createElement(Surface, { documentId: runtimeFixture.nextPainted }));
    expect(view.getByTestId("picture-count").textContent).toBe("0");
    view.rerender(React.createElement(Surface, { documentId: runtimeFixture.painted }));
    expect(view.getByTestId("picture-count").textContent).toBe("1");
  } finally { transfer?.drop(); cleanup(); }
});
