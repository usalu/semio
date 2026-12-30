// @vitest-environment jsdom
/** ⏪️ A late failed transform must not discard the next transform draft. */
import { act, cleanup, fireEvent, render, waitFor } from "@semio-tech/ui-react/test";
import { createRef } from "react";
import { mat2d } from "gl-matrix";
import { afterEach, expect, it, vi } from "vitest";
import { TransformOverlay } from "../../🟦️.tsx";
import geometry from "../🧫️fixtures/🔣️.json";
import fixture from "./🔣️.json";

vi.mock("@semio-tech/ui-react", async original => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: "en" } }) }));
afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

for (const row of fixture.cases) it(`handles ${row.outcome} with newer draft=${row.newer}`, async () => {
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  const container = createRef<HTMLDivElement>();
  const camera = { current: { x: 0, y: 0, zoom: 1 }, subscribe: () => () => {} };
  let settle!: (result: { kind: string }) => void, fail!: (reason: Error) => void;
  const first = new Promise<{ kind: string }>((resolve, reject) => { settle = resolve; fail = reject; });
  const dispatch = vi.fn().mockReturnValueOnce(first).mockResolvedValue({ kind: "applied" });
  const view = render(<div ref={container}><TransformOverlay tool="transformFree" documentJson={JSON.stringify(geometry.document)} assetsJson="{}" assetExtentsJson={JSON.stringify(geometry.assetExtents)} selectionJson={JSON.stringify([geometry.layer.id])} paintTarget="pixels" camera={camera} container={container} dispatch={dispatch} onWheel={() => {}} onPreview={() => {}} autoSelect={false} pick={() => null} /></div>);
  const field = view.getByRole("application", { name: "Free Transform" });
  fireEvent.keyDown(field, { key: fixture.firstKey });
  fireEvent.keyDown(field, { key: "Enter" });
  expect(dispatch).toHaveBeenCalledTimes(1);
  expect(dispatch.mock.calls[0]![0]).toBe(fixture.action);
  if (row.newer) fireEvent.keyDown(field, { key: fixture.nextKey });
  await act(async () => { if (row.outcome === "throw") fail(new Error("dispatch failed")); else settle({ kind: row.outcome }); await first.catch(() => {}); });
  if (row.outcome !== "applied") await waitFor(() => expect(view.getByRole("status").textContent).toBe(fixture.notice));
  if (!row.newer) {
    fireEvent.keyDown(field, { key: "Enter" });
    expect(dispatch).toHaveBeenCalledTimes(1);
    fireEvent.keyDown(field, { key: fixture.nextKey });
  }
  fireEvent.keyDown(field, { key: "Enter" });
  expect(dispatch).toHaveBeenCalledTimes(2);
  expect(dispatch.mock.calls[1]![0]).toBe(fixture.action);
  const oracle = mat2d.create();
  if (row.newer) mat2d.translate(oracle, oracle, [1, 0]);
  mat2d.translate(oracle, oracle, [0, 1]);
  expect(dispatch.mock.calls[1]![1].controls).toMatchObject({ translateX: oracle[4], translateY: oracle[5] });
});
