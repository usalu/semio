import * as React from "react";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { PNG } from "pngjs";
import { afterEach, expect, it, vi } from "vitest";
import { PendingPictureV1, showPendingImportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🧪️tests/🔣️.json";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });
for (const [locale, cancel] of [["en", "Cancel import"], ["de", "Import abbrechen"]] as const) it(`shows progress and cancels in ${locale}`, () => {
  const shell = {}, owner = { plugin: fixture.pluginId, app: "raster", instance: fixture.instanceId, window: fixture.windowId };
  const abort = vi.fn();
  render(<PendingPictureV1 shell={shell} owner={owner} locale={locale} />);
  let pending: ReturnType<typeof showPendingImportV1>;
  act(() => { pending = showPendingImportV1({ shell, owner, name: fixture.fileName, preview: "blob:preview", current: () => true, cancel: abort }); });
  expect(screen.getByRole("progressbar", { name: fixture.fileName }).getAttribute("value")).toBe("0");
  act(() => pending.sent(0.25));
  expect(screen.getByRole("progressbar", { name: fixture.fileName }).getAttribute("value")).toBe("0.25");
  fireEvent.click(screen.getByRole("button", { name: `${cancel} · ${fixture.fileName}` }));
  expect(abort).toHaveBeenCalledOnce();
  expect(screen.queryByRole("progressbar")).toBeNull();
});

function pendingPng(read?: (bytes: ArrayBuffer) => Promise<ArrayBuffer>): File {
  const data = PNG.sync.write(new PNG({ width: 4, height: 3 }));
  const bytes = Uint8Array.from(data).buffer;
  const file = new File([bytes], "sample.png", { type: "image/png" });
  file.slice = () => ({ arrayBuffer: () => read ? read(bytes) : Promise.resolve(bytes) }) as Blob;
  return file;
}

it("retires a late bitmap when the originating pending picture is cancelled", async () => {
  const target = { shell: {}, owner: { plugin: fixture.pluginId, app: "raster", instance: fixture.instanceId, window: fixture.windowId } };
  const cancel = vi.fn(), close = vi.fn();
  let resolveBitmap!: (image: object) => void;
  const decode = vi.fn(() => new Promise(resolve => { resolveBitmap = resolve; }));
  vi.stubGlobal("createImageBitmap", decode);
  render(<PendingPictureV1 {...target} locale="en" />);
  act(() => { showPendingImportV1({ ...target, name: "sample.png", file: pendingPng(), current: () => true, cancel }); });
  await waitFor(() => expect(decode).toHaveBeenCalledOnce());
  fireEvent.click(screen.getByRole("button", { name: "Cancel import · sample.png" }));
  await act(async () => { resolveBitmap({ width: 4, height: 3, close }); });
  expect(cancel).toHaveBeenCalledOnce();
  expect(close).toHaveBeenCalledOnce();
  expect(screen.queryByRole("progressbar")).toBeNull();
});

it("skips bitmap decode when the pending slot is dropped during header reading", async () => {
  const target = { shell: {}, owner: { plugin: fixture.pluginId, app: "raster", instance: fixture.instanceId, window: fixture.windowId } };
  const decode = vi.fn();
  vi.stubGlobal("createImageBitmap", decode);
  let resolveHeader!: () => void;
  const source = pendingPng(bytes => new Promise(resolve => { resolveHeader = () => resolve(bytes); }));
  const pending = showPendingImportV1({ ...target, name: "sample.png", file: source, current: () => true, cancel: () => {} });
  expect(resolveHeader).toBeTypeOf("function");
  pending.drop();
  await act(async () => { resolveHeader(); });
  expect(decode).not.toHaveBeenCalled();
});
