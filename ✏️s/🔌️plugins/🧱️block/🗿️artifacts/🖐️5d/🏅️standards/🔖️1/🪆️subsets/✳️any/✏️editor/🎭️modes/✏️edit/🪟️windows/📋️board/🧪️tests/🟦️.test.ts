import { expect, test } from "bun:test";
import { polygonContains } from "d3-polygon";
import editor from "../../../../../🧩️entities/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { JsonLayersCanvasSession } from "../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import law from "../../../../../../../../../../../../🧪️tests/🧫️fixtures/🔣️plan5d.json" with { type: "json" };
import { pickSelectArgs } from "../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎯️local-select/🟦️.ts";

test("the Canvas host selects a grip and ignores the part projection", () => {
  const [x, y, width, height] = law.gripBounds;
  const bodyWidth = law.presentation.width;
  const layers = [
    { role: "meta", pickSelect: true, pick: law.pick },
    { id: "part", role: "overlay", kind: "circle", x: -bodyWidth / 2, y: -bodyWidth / 2, width: bodyWidth, height: bodyWidth },
    { id: law.interaction.target.id, role: "handle", kind: "circle", x, y, width, height },
  ];
  const [markerX, markerY] = law.interaction.marker;
  const selected = pickSelectArgs(layers, [markerX!, markerY!], 8, "replace");
  expect(selected?.domainId).toBe(law.pick.domainId);
  expect(JSON.parse(selected?.targets ?? "[]")).toEqual([law.interaction.target]);
  const [bodyX, bodyY] = law.interaction.body;
  expect(pickSelectArgs(layers, [bodyX!, bodyY!], 8, "replace")?.targets).toBe("[]");
});

test("the fixture independently calculates the planar grip bounds", () => {
  const { angle, radius } = law.grip;
  const center = [radius * Math.cos(angle), radius * Math.sin(angle)];
  const half = Math.max(law.presentation.width, law.presentation.height) * 0.04;
  [center[0]! - half, center[1]! - half, 2 * half, 2 * half].forEach((value, at) => expect(value).toBeCloseTo(law.gripBounds[at]!, 9));
});

const gestures = editor.planGestures;
const centres = editor.document.grips.map((grip) => [grip.radius * Math.cos(grip.angle), grip.radius * Math.sin(grip.angle)] as [number, number]);

function plan(selected: readonly string[]) {
  globalThis.requestAnimationFrame = () => 1;
  globalThis.cancelAnimationFrame = () => undefined;
  const picks: string[][] = [];
  const drags: { readonly action: string; readonly args: Record<string, unknown> }[] = [];
  const cameras: unknown[] = [];
  const radius = editor.document.partRadius;
  const half = 0.04 * 2 * radius;
  const layers = JSON.stringify([
    { role: "meta", ...gestures.meta },
    { id: "part", role: "overlay", kind: "circle", x: -radius, y: -radius, width: 2 * radius, height: 2 * radius },
    ...editor.document.grips.map((grip, index) => ({ id: `grip:${grip.id}`, role: "handle", kind: "circle", x: centres[index]![0] - half, y: centres[index]![1] - half, width: 2 * half, height: 2 * half })),
    ...(selected.length ? [{ role: "meta", gumball: { selectionIds: selected } }] : []),
  ]);
  const picked = (args: Record<string, unknown>) => void picks.push((JSON.parse(args.targets as string) as { readonly id: string }[]).map((target) => target.id));
  const session = new JsonLayersCanvasSession(() => layers, { x: 0, y: 0, zoom: 2 }, (camera) => cameras.push(camera), undefined, undefined, () => undefined, undefined, undefined, undefined, picked, undefined, undefined, (action, args) => void drags.push({ action, args }));
  session.setSize(400, 300, 1);
  return { session, picks, drags, cameras };
}

const screen = ([x, y]: readonly number[]): [number, number] => [x! * 2 + 200, y! * 2 + 150];
const none = { shift: false, ctrl: false, meta: false, alt: false };
function drag(session: JsonLayersCanvasSession, from: [number, number], to: [number, number], modifiers: typeof none & { pointerType?: "touch" }) {
  session.pointerDown(from[0], from[1], 0, false, modifiers);
  session.pointerMove(to[0], to[1], modifiers);
  session.pointerUp(to[0], to[1], modifiers);
}

test("pressing an unselected grip selects and moves it in one drag", () => {
  const { session, picks, drags, cameras } = plan([]);
  const index = editor.document.grips.findIndex((grip) => `grip:${grip.id}` === gestures.moves.from);
  const [dx, dy] = gestures.moves.by as [number, number];
  drag(session, screen(centres[index]!), screen([centres[index]![0] + dx, centres[index]![1] + dy]), none);
  expect(picks).toEqual([[gestures.moves.from]]);
  expect(drags.map((entry) => entry.action)).toEqual(["translateSelection"]);
  expect(drags[0]!.args.ids).toEqual([gestures.moves.from]);
  expect(drags[0]!.args.dx as number).toBeCloseTo(dx, 9);
  expect(drags[0]!.args.dy as number).toBeCloseTo(dy, 9);
  expect(cameras).toEqual([]);
});

test("a marquee takes the grips inside it and not the part", () => {
  const { session, picks, drags, cameras } = plan([]);
  const { from, to, selects } = gestures.marquee;
  const corners: [number, number][] = [from as [number, number], [to[0]!, from[1]!], to as [number, number], [from[0]!, to[1]!]];
  expect(editor.document.grips.filter((_, index) => polygonContains(corners, centres[index]!)).map((grip) => `grip:${grip.id}`)).toEqual(selects);
  drag(session, screen(from), screen(to), none);
  expect(picks).toEqual([selects]);
  expect(drags).toEqual([]);
  expect(cameras).toEqual([]);
});

test("an arrow burst moves the selected grips once", async () => {
  const selected = [gestures.moves.from];
  const { session, drags } = plan(selected);
  for (const [key, large] of gestures.nudge.keys as [string, boolean][]) {
    expect(session.nudgeKeyDown(key, large)).toBe(true);
    session.nudgeKeyUp(key);
  }
  await new Promise((resolve) => setTimeout(resolve, 450));
  expect(drags).toEqual([{ action: "translateSelection", args: { ids: selected, dx: gestures.nudge.delta[0], dy: gestures.nudge.delta[1], free: true } }]);
});

test("one finger on empty plan still pans", () => {
  const { session, picks, drags, cameras } = plan([]);
  drag(session, screen(gestures.touch.from), screen(gestures.touch.to), { ...none, pointerType: "touch" });
  expect(picks).toEqual([]);
  expect(drags).toEqual([]);
  expect(cameras.length).toBeGreaterThan(0);
});
