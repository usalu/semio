/** 🎮️ The world keeps its scene while its bound WebGL canvas recovers or is retried. */
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { useWorldCanvasDeviceV1 } from "../../🎮️canvas-device/🟦️.ts";
import fixture from "../../🧫️fixtures/🎮️canvas-device/🔣️.json";

afterEach(cleanup);

function lose(canvas: HTMLCanvasElement): boolean {
  const event = new Event(fixture.lost.event, { cancelable: true });
  Object.defineProperty(event, "statusMessage", { value: fixture.lost.fault.message });
  const delivered = canvas.dispatchEvent(event);
  return !delivered;
}

describe("World canvas device recovery", () => {
  it("retires the bound canvas's uploads synchronously and releases a fresh context on retry", () => {
    const canvas = document.createElement("canvas");
    const retire = vi.fn();
    const { result } = renderHook(() => useWorldCanvasDeviceV1(true, retire));
    act(() => result.current.canvasReady({ domElement: canvas }));
    expect(retire).not.toHaveBeenCalled();
    act(() => {
      expect(lose(canvas)).toBe(true);
      expect(retire).toHaveBeenCalledOnce();
      lose(canvas);
      expect(retire).toHaveBeenCalledOnce();
    });
    act(() => { canvas.dispatchEvent(new Event(fixture.restored.event)); });
    expect(retire).toHaveBeenCalledOnce();
    act(() => result.current.retry());
    expect(retire).toHaveBeenCalledTimes(2);
    expect(lose(canvas)).toBe(false);
  });

  it("reports a recoverable fault and clears it when the same canvas is restored", () => {
    const canvas = document.createElement("canvas");
    const { result } = renderHook(() => useWorldCanvasDeviceV1(true));
    act(() => result.current.canvasReady({ domElement: canvas }));
    act(() => { expect(lose(canvas)).toBe(fixture.lost.canceled); });
    expect(result.current.fault).toMatchObject(fixture.lost.fault);
    act(() => { canvas.dispatchEvent(new Event(fixture.restored.event)); });
    expect(result.current).toMatchObject({ fault: fixture.restored.fault, attempt: fixture.restored.attempt });
  });

  it("retries with a fresh canvas and rejects a late binding or event from the previous attempt", () => {
    const previous = document.createElement("canvas");
    const replacement = document.createElement("canvas");
    const { result } = renderHook(() => useWorldCanvasDeviceV1(true));
    const previousReady = result.current.canvasReady;
    act(() => previousReady({ domElement: previous }));
    act(() => { expect(lose(previous)).toBe(true); });
    act(() => {
      result.current.retry();
      previousReady({ domElement: previous });
    });
    expect(result.current).toMatchObject({ fault: fixture.retried.fault, attempt: fixture.retried.attempt });
    expect(lose(previous)).toBe(fixture.retried.oldCanvasLossCanceled);
    act(() => result.current.canvasReady({ domElement: replacement }));
    act(() => { expect(lose(replacement)).toBe(true); });
    previous.dispatchEvent(new Event(fixture.restored.event));
    expect(result.current.fault?.code).toBe(fixture.lost.fault.code);
  });

  it("clears the previous device fault when the same attempt binds a different canvas", () => {
    const previous = document.createElement("canvas");
    const next = document.createElement("canvas");
    const { result } = renderHook(() => useWorldCanvasDeviceV1(true));
    act(() => result.current.canvasReady({ domElement: previous }));
    act(() => { expect(lose(previous)).toBe(true); });
    act(() => result.current.canvasReady({ domElement: next }));
    expect(result.current.fault).toBeNull();
    expect(lose(previous)).toBe(false);
    act(() => { expect(lose(next)).toBe(true); });
    expect(result.current.fault).toMatchObject(fixture.lost.fault);
  });

  it("detaches with the scene and on unmount", () => {
    const first = document.createElement("canvas");
    const next = document.createElement("canvas");
    const { result, rerender, unmount } = renderHook(useWorldCanvasDeviceV1, { initialProps: true });
    act(() => result.current.canvasReady({ domElement: first }));
    act(() => { expect(lose(first)).toBe(true); });
    rerender(false);
    expect(lose(first)).toBe(false);
    expect(result.current.fault).toBeNull();
    rerender(true);
    expect(lose(first)).toBe(false);
    act(() => result.current.canvasReady({ domElement: next }));
    unmount();
    expect(lose(next)).toBe(false);
  });
});
