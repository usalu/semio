/** 📌️ The lost-stroke rows of the shared fixture, replayed over the preview ledger and the resends as the overlay uses them;
 * the paint crate replays the same rows. Joined points are checked with lodash. */
import { expect, test } from "bun:test";
import flatten from "lodash/flatten";
import { HeldPreviews, type PressLedger } from "../../📌️held-previews/🟦️.ts";
import { Resends } from "../../📮️resend/🟦️.ts";
import fixture from "../../../../../../../../../../🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/📌️held-previews/🔣️.json";

type Publication = { session: string; applied?: number[]; refused?: number[]; withdrawn?: number[]; failed?: number[] };
type Step = { paint?: number; brush?: number; reject?: number; publication?: Publication; held?: number[]; resent?: number[]; lost?: number };

for (const row of fixture.lost as { name: string; steps: Step[] }[]) test(`lost previews: ${row.name}`, () => {
  const held = new HeldPreviews(), resends = new Resends(), press = (index: number) => `press-${index}`;
  let size = fixture.host.brush.size;
  const style = () => JSON.stringify([size]);
  const expected = (step: Step) => ({ held: step.held!.map(press), resent: step.resent!.map(press), lost: step.lost! });
  const sendAgain = (lost: number) => {
    const edits = resends.take();
    for (const edit of edits) resends.sent(edit, style());
    return { held: held.entries.map(entry => entry.press), resent: edits.map(edit => edit.args.press), lost };
  };
  for (const step of row.steps) {
    if (step.paint !== undefined) {
      held.add(press(step.paint), "layer", "pixels", "d0");
      const [x, y] = fixture.host.strokes[step.paint]!;
      resends.sent({ action: "paintStroke", args: { layerId: "layer", tool: "brush", xs: [x], ys: [y], press: press(step.paint) } }, style());
    } else if (step.brush !== undefined) size = step.brush;
    else if (step.reject !== undefined) {
      const lost = resends.rejected(press(step.reject), style);
      if (lost) held.remove(press(step.reject));
      expect(sendAgain(lost ? 1 : 0)).toEqual(expected(step));
    } else {
      const { session, ...lists } = step.publication!;
      const ledger = Object.fromEntries(Object.entries(lists).map(([name, indexes]) => [name, (indexes as number[]).map(press)])) as PressLedger;
      const restart = held.restart(session);
      resends.restarted(session);
      held.observe({ presses: { layer: ledger }, picture: () => ({ named: ledger.applied?.length ? "d1" : "d0", shown: "d0" }) });
      const failed = resends.observe({ layer: ledger }, style);
      for (const gone of failed.gone) held.remove(gone);
      expect(sendAgain(restart.lost + failed.lost)).toEqual(expected(step));
    }
  }
});

test("a streamed stroke is remembered whole and sent again without a phase", () => {
  const resends = new Resends(), tick = (xs: number[], phase?: string) => resends.sent({ action: "paintStroke", args: { press: "g", xs, ys: xs.map(x => -x), ...(phase ? { phase } : {}) } }, "s");
  const batches = [[1, 2], [3, 4], [5]];
  tick(batches[0]!, "stream"); tick(batches[1]!, "stream");
  expect(resends.observe({}, () => "s")).toEqual({ gone: [], lost: 0 });
  tick(batches[2]!, "commit");
  resends.observe({ layer: { failed: ["g"] } }, () => "s");
  const [edit, ...rest] = resends.take();
  expect(rest).toEqual([]);
  expect(edit!.args).toEqual({ press: "g", xs: flatten(batches), ys: flatten(batches).map(x => -x) });
});

test("a stroke too long to send whole, or one still streaming, is lost when it fails", () => {
  for (const [phase, count] of [["stream", 2], ["commit", 1500]] as const) {
    const resends = new Resends(), args = (part: string) => ({ action: "paintStroke", args: { press: "g", xs: Array(count).fill(0), ys: Array(count).fill(0), phase: part } });
    resends.sent(args("stream"), "s"); resends.sent(args(phase), "s");
    expect(resends.observe({ layer: { failed: ["g"] } }, () => "s")).toEqual({ gone: ["g"], lost: 1 });
    expect(resends.take()).toEqual([]);
  }
});
