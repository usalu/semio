import { afterEach, expect, test, vi } from "vitest";
import { renderHook, cleanup, act } from "@testing-library/react";
import { equalByteArrays } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧮️bytes/🟦️.ts";
import { useEditorFileReads } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts";
import { SCOPED_TRUSTED_MODULE_PROXY_V1, SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 } from "../../../../../../../🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🛰️scoped-proxy/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🛰️scoped-proxy/🔣️.json";
import rows from "./source-gap-fixture.json";

afterEach(() => { cleanup(); vi.unstubAllGlobals(); });
test("byte views and wire arrays agree with Buffer equality", () => {
  for (const row of rows) {
    const backing = new Uint8Array([99, ...row.left, 88]);
    const view = backing.subarray(1, backing.length - 1);
    const expected = Buffer.from(row.left).equals(Buffer.from(row.right));
    expect(equalByteArrays(view, row.right)).toBe(expected);
  }
});
test("proxy exports the authoritative schema policy", () => {
  expect(SCOPED_TRUSTED_MODULE_PROXY_V1).toEqual(schema["x-semio-policy"]);
  expect(SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1).toBe(schema["x-semio-policy"].mount);
});
test("an editor cancellation and unmount cannot publish late file reads", () => {
  const readers: any[] = [];
  class Reader { result: string | null = null; onload: (() => void) | null = null; onerror: (() => void) | null = null; abort = vi.fn(); readAsDataURL() {} constructor() { readers.push(this); } }
  vi.stubGlobal("FileReader", Reader);
  const got = vi.fn(), hook = renderHook(() => useEditorFileReads());
  act(() => hook.result.current.read(new File(["x"], "x"), got));
  act(() => hook.result.current.cancel());
  readers[0].result = "data:late"; readers[0].onload();
  expect(readers[0].abort).toHaveBeenCalledOnce(); expect(got).not.toHaveBeenCalled();
  act(() => hook.result.current.read(new File(["x"], "x"), got));
  hook.unmount(); readers[1].result = "data:later"; readers[1].onload();
  expect(readers[1].abort).toHaveBeenCalledOnce(); expect(got).not.toHaveBeenCalled();
});
