// @vitest-environment jsdom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { Box3, Vector3 } from "three";
import { expect, test, vi } from "vitest";
import { mergeWorldDrawingBoundsV1 } from "../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/🌐️world3d/✏️drawing-plane/🟦️.ts";
import { WorldDrawingPlanesV1 } from "../../✏️drawing-planes/🟦️.tsx";
import fixture from "./🔣️.json";

vi.mock("@react-three/drei/web/Html.js", () => ({ Html: ({ children }: import("react").PropsWithChildren) => <>{children}</> }));
vi.mock("@react-three/fiber", async (importOriginal) => ({
  ...await importOriginal<typeof import("@react-three/fiber")>(),
  useThree: () => invalidate,
}));
const invalidate = vi.fn();

test("a mounted drawing plane exposes its selection and adds and releases its world bounds", async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  const context = {
    clearRect: vi.fn(), setTransform: vi.fn(), save: vi.fn(), restore: vi.fn(), fillText: vi.fn(),
    canvas: { width: 10, height: 10 },
    getImageData: () => ({ data: new Uint8ClampedArray(400) }),
    getTransform: () => ({ a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 }),
  };
  const canvas = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockImplementation((type: string) => type === "2d" ? context as never : null);
  const mount = document.createElement("div");
  document.body.append(mount);
  const root = createRoot(mount);
  const select = vi.fn();
  const report = vi.fn();
  const render = (planes: unknown[]) => act(async () => root.render(<WorldDrawingPlanesV1 planesJson={JSON.stringify(planes)} select={select} report={report} />));
  try {
    await render([fixture.plane, { ...fixture.plane, id: "broken", axisY: fixture.plane.axisX }]);
    const buttons = mount.querySelectorAll("button");
    expect(buttons).toHaveLength(1);
    expect(buttons[0]!.textContent).toBe(fixture.plane.label);
    buttons[0]!.focus();
    expect(document.activeElement).toBe(buttons[0]);
    await act(async () => buttons[0]!.dispatchEvent(new MouseEvent("click", { bubbles: true, shiftKey: true })));
    expect(select).toHaveBeenCalledWith(fixture.plane.interactionId, expect.objectContaining({ shiftKey: true }));
    expect(context.fillText).toHaveBeenCalledWith("A", 2, 6);
    expect(report).toHaveBeenLastCalledWith(fixture.plane.id, fixture.bounds);
    const { bounds: [loX, loY, hiX, hiY], origin, axisX, axisY } = fixture.plane;
    const corners = [[loX!, loY!], [hiX!, loY!], [hiX!, hiY!], [loX!, hiY!]].map(([x, y]) =>
      new Vector3().fromArray(origin).addScaledVector(new Vector3().fromArray(axisX), x!).addScaledVector(new Vector3().fromArray(axisY), y!));
    const oracle = new Box3().setFromPoints(corners).union(new Box3(new Vector3().fromArray(fixture.solidBounds[0]!), new Vector3().fromArray(fixture.solidBounds[1]!)));
    expect([oracle.min.toArray(), oracle.max.toArray()]).toEqual(fixture.combinedBounds);
    expect(mergeWorldDrawingBoundsV1(fixture.solidBounds as [[number, number, number], [number, number, number]], [fixture.bounds as [[number, number, number], [number, number, number]]])).toEqual(fixture.combinedBounds);
    await render([
      { ...fixture.plane, id: "second-plane", interactionId: "second-target" },
      { ...fixture.plane, id: "own-target", interactionId: undefined },
      { ...fixture.plane, id: "overflow", origin: [1e308, 0, 0], axisX: [1e308, 0, 0] },
      { ...fixture.plane, id: "float32-overflow", origin: [1e40, 0, 0] },
    ]);
    const visible = mount.querySelectorAll("button");
    expect(visible).toHaveLength(2);
    await act(async () => visible[0]!.click());
    expect(select).toHaveBeenLastCalledWith("second-target", expect.any(Object));
    await act(async () => visible[1]!.click());
    expect(select).toHaveBeenLastCalledWith("own-target", expect.any(Object));
    await render([]);
    expect(mount.querySelector("button")).toBeNull();
    expect(report).toHaveBeenCalledWith(fixture.plane.id, null);
    expect(report).toHaveBeenCalledWith("second-plane", null);
    expect(report).toHaveBeenCalledWith("own-target", null);
  } finally {
    await act(async () => root.unmount());
    mount.remove();
    canvas.mockRestore();
    vi.unstubAllGlobals();
  }
});
