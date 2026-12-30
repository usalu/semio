import * as React from "react";
import { render, fireEvent, within, cleanup } from "@testing-library/react";
import { expect, test, vi } from "vitest";
const decode = vi.hoisted(() => vi.fn());
vi.mock("./🟦️.ts", async (original) => ({ ...await original<typeof import("./🟦️.ts")>(), decodePendingPictureV1: decode }));
import { createPendingPicturesV1 } from "./🟦️.ts";
import { showPendingImportV1, PendingPictureV1 } from "./🟦️.tsx";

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

test("cancels the exact slot even when its captured owner is no longer current", () => {
  const shell = {}, owner = { plugin: "raster", app: "raster", instance: 1, window: "one" }, other = { ...owner, window: "two" };
  let current = true; const abort = vi.fn(), otherAbort = vi.fn();
  const original = showPendingImportV1({ shell, owner, name: "old.png", current: () => current, cancel: abort });
  const second = showPendingImportV1({ shell, owner: other, name: "new.png", current: () => true, cancel: otherAbort });
  const view = render(React.createElement(PendingPictureV1, { shell, owner, locale: "en" }));
  current = false;
  const chip = view.container.querySelector("[data-paint2d-pending-import]")!;
  const button = within(chip as HTMLElement).getByRole("button", { name: "Cancel import · old.png" });
  fireEvent.click(button); fireEvent.click(button);
  expect(abort).toHaveBeenCalledOnce(); expect(otherAbort).not.toHaveBeenCalled();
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
