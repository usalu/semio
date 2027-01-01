/** ✊️ Marquee and press-and-move on a canvas that selects on click: one drag selects what the region holds, or selects and moves what was pressed; `d3-polygon` judges the region. */
import { polygonContains } from "d3-polygon";
import { DOMMatrix } from "@napi-rs/canvas";
import { describe, expect, it } from "bun:test";
import { JsonLayersCanvasSession } from "../../🗂️layers-session/🟦️.ts";
import fixture from "../🧫️fixtures/✊️pick-drag/🔣️.json" with { type: "json" };

const [width, height] = fixture.viewport as [number, number];
const world = ([x, y]: readonly number[]): [number, number] => [(x! - width / 2) / fixture.camera.zoom + fixture.camera.x, (y! - height / 2) / fixture.camera.zoom + fixture.camera.y];

function mounted(selected: readonly string[], mode?: "additive") {
  globalThis.requestAnimationFrame = () => 1;
  globalThis.cancelAnimationFrame = () => undefined;
  const picks: Record<string, unknown>[] = [];
  const drags: { readonly action: string; readonly args: Record<string, unknown> }[] = [];
  const cameras: unknown[] = [];
  const layers = JSON.stringify([
    fixture.meta,
    ...fixture.points.map((point) => ({ id: point.id, kind: "circle", role: "handle", x: point.centre[0]! - point.radius, y: point.centre[1]! - point.radius, width: point.radius * 2, height: point.radius * 2 })),
    ...(selected.length ? [{ role: "meta", utility: fixture.gumballUtility, gumball: { selectionIds: selected } }] : []),
  ]);
  const session = new JsonLayersCanvasSession(() => layers, { ...fixture.camera }, (camera) => cameras.push(camera), undefined, undefined, () => mode, undefined, undefined, undefined, (args) => void picks.push(args), undefined, () => fixture.windowUtility, (action, args) => void drags.push({ action, args }));
  session.setSize(width, height, 1);
  return { session, picks, drags, cameras };
}

const targets = (args: Record<string, unknown>) => (JSON.parse(args.targets as string) as { readonly id: string }[]).map((target) => target.id);
const none = { shift: false, ctrl: false, meta: false, alt: false };

describe("a drag on a canvas that selects on click", () => {
  for (const [selected, region] of fixture.selections.flatMap((selected) => fixture.regions.map((region) => [selected, region] as const))) {
    it(`marquee ${region.name} with ${selected.length} selected selects what the region holds`, () => {
      const modifiers = { ...none, ...region.modifiers };
      const { session, picks, drags, cameras } = mounted(selected);
      session.pointerDown(region.from[0]!, region.from[1]!, 0, false, modifiers);
      session.pointerMove((region.from[0]! + region.to[0]!) / 2, (region.from[1]! + region.to[1]!) / 2, modifiers);
      session.pointerMove(region.to[0]!, region.to[1]!, modifiers);
      expect(picks).toEqual([]);
      session.pointerUp(region.to[0]!, region.to[1]!, modifiers);
      const corners = [region.from, [region.to[0]!, region.from[1]!], region.to, [region.from[0]!, region.to[1]!]].map(world);
      expect(fixture.points.filter((point) => polygonContains(corners, point.centre as [number, number])).map((point) => point.id)).toEqual(region.selects);
      expect(picks).toHaveLength(1);
      expect(targets(picks[0]!)).toEqual(region.selects);
      expect(picks[0]!.merge).toBe(region.merge);
      expect(drags).toEqual([]);
      expect(cameras).toEqual([]);
    });
  }

  for (const selected of fixture.selections) {
    it(`a click on empty canvas clears ${selected.length} selected`, () => {
      const { session, picks, drags, cameras } = mounted(selected);
      session.pointerDown(fixture.click.at[0]!, fixture.click.at[1]!, 0, false, none);
      session.pointerUp(fixture.click.at[0]!, fixture.click.at[1]!, none);
      expect(picks.map(targets)).toEqual([fixture.click.selects]);
      expect(drags).toEqual([]);
      expect(cameras).toEqual([]);
    });
  }

  for (const touch of fixture.touch) {
    it(touch.name, () => {
      const { session, picks, drags, cameras } = mounted([], touch.additive ? "additive" : undefined);
      const finger = { ...none, pointerType: "touch" as const };
      session.pointerDown(touch.from[0]!, touch.from[1]!, 0, false, finger);
      session.pointerMove(touch.to[0]!, touch.to[1]!, finger);
      session.pointerUp(touch.to[0]!, touch.to[1]!, finger);
      expect(picks.map(targets)).toEqual(touch.selects ? [touch.selects] : []);
      expect(cameras.length > 0).toBe(touch.pans);
      expect(drags).toEqual([]);
    });
  }

  for (const move of fixture.moves) {
    it(`pressing a ${move.name} target moves it in the same drag`, () => {
      const { session, picks, drags, cameras } = mounted(move.selected);
      session.pointerDown(move.from[0]!, move.from[1]!, 0, false, none);
      session.pointerMove(move.to[0]!, move.to[1]!, none);
      expect(drags).toEqual([]);
      session.pointerUp(move.to[0]!, move.to[1]!, none);
      expect(picks.map(targets)).toEqual(move.selects ? [move.selects] : []);
      expect(drags).toEqual([{ action: move.action, args: { ids: move.ids, dx: move.delta[0], dy: move.delta[1] } }]);
      expect(cameras).toEqual([]);
    });
  }

  for (const burst of fixture.bursts) {
    it(`sends the arrow burst "${burst.name}" as one move`, async () => {
      const { session, drags } = mounted(burst.selected);
      for (const [key, large] of burst.keys as [string, boolean][]) {
        expect(session.nudgeKeyDown(key, large)).toBe(burst.selected.length > 0);
        session.nudgeKeyUp(key);
      }
      expect(drags).toEqual([]);
      await new Promise((resolve) => setTimeout(resolve, 450));
      expect(drags).toEqual(burst.delta ? [{ action: "translateSelection", args: { ids: burst.selected, dx: burst.delta[0], dy: burst.delta[1], free: true } }] : []);
    });
  }


  for (const trial of fixture.nudgeReleases) {
    it(trial.name, async () => {
      const { session, drags } = mounted(trial.selected);
      const position = new DOMMatrix();
      try {
        for (const step of trial.steps) {
          if (step.down !== undefined) {
            expect(session.nudgeKeyDown(step.down, step.large ?? false)).toBe(true);
            position.translateSelf(...step.offset as [number, number]);
          } else if (step.up !== undefined) {
            session.nudgeKeyUp(step.up);
          } else {
            await new Promise(resolve => setTimeout(resolve, step.waitMs));
            expect(drags).toHaveLength(step.commits!);
          }
        }
        expect([position.e, position.f]).toEqual(trial.delta);
        expect(drags).toEqual([{ action: "translateSelection", args: { ids: trial.selected, dx: position.e, dy: position.f, free: true } }]);
      } finally { session.cancelGesture(); }
    }, 7500);
  }

  it("drops a nudge burst on cancel and ignores other keys", async () => {
    const { session, drags } = mounted(["handle:a"]);
    expect(session.nudgeKeyDown("a", false)).toBe(false);
    session.nudgeKeyDown("ArrowLeft", false);
    expect(session.cancelGesture()).toBe(true);
    await new Promise((resolve) => setTimeout(resolve, 450));
    expect(drags).toEqual([]);
  });

  it("changes nothing when the drag is cancelled", () => {
    const { session, picks, drags } = mounted([]);
    session.pointerDown(120, 90, 0, false, none);
    session.pointerMove(150, 70, none);
    expect(session.cancelGesture()).toBe(true);
    session.pointerUp(150, 70, none);
    expect(drags).toEqual([]);
    expect(picks).toHaveLength(1);
    expect(session.holdsGesture()).toBe(false);
  });

  it("still picks on a click without travel", () => {
    const { session, picks, drags } = mounted([]);
    session.pointerDown(120, 90, 0, false, none);
    session.pointerUp(120, 90, none);
    expect(picks.map(targets)).toEqual([["handle:a"]]);
    expect(drags).toEqual([]);
  });
});
