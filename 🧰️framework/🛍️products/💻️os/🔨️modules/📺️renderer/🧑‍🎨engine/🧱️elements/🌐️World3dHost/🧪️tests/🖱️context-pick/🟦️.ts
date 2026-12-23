/** 🖱️ A 3D context menu selects the instance drawn under the pointer first, unless it is selected, the pointer is on nothing, the menu came from the keyboard or a gesture runs. */
import { expect, it, vi } from "vitest";

const drawn = vi.hoisted(() => ({ id: null as string | null }));
vi.mock("../../🎯️marquee-and-bridges/🟦️.tsx", async (actual) => ({ ...(await actual<object>()), resolveClickInstanceId: () => drawn.id }));
const { world3dContextPickV1 } = await import("../../📐️working-plane/🟦️.ts");

const instances = [{ id: "wall", interactionId: "w-1", interactionGranularityId: "wall" }] as never;
const rows: readonly (readonly [string, { button: number; ctrlKey?: boolean }, string | null, { ids?: string[]; componentIds?: number[]; engagementGesture?: boolean }, string | null, string | null])[] = [
  ["right click on an unselected element selects it", { button: 2 }, "wall", {}, "wall", "w-1"],
  ["ctrl click does the same", { button: 0, ctrlKey: true }, "wall", {}, "wall", "w-1"],
  ["a selected element stays", { button: 2 }, "wall", { ids: ["wall"] }, "wall", null],
  ["empty space keeps the selection", { button: 2 }, null, { ids: ["slab"] }, null, null],
  ["the menu key picks nothing", { button: 0 }, "wall", {}, null, null],
  ["a running gesture keeps the selection", { button: 2 }, "wall", { engagementGesture: true }, "wall", null],
  ["a component selection stays", { button: 2 }, "wall", { componentIds: [1] }, "wall", null],
];

it.each(rows)("%s", (_, press, under, selection, id, picked) => {
  drawn.id = under;
  const result = world3dContextPickV1({ clientX: 0, clientY: 0, ctrlKey: false, ...press }, { domainId: "elements", granularity: "element", selection, instances, meshes: [] as never, rect: { left: 0, top: 0 }, camera: {} as never });
  expect([result.id, result.pick && JSON.parse(result.pick.args.targets)]).toEqual([id, picked && [{ granularity: "wall", id: picked }]]);
});
