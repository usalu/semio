
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🎬️surface-behavior/🔣️.json";

import content from "../../🧱️elements/🛰️Dock/🧪️tests/🧫️fixtures/surface-content.json";
import { surfaceContentLayout } from "../../🧱️elements/🗣️Interpreter/🖼️surface-views/content-layout";

describe("app-backed surface behavior", () => {
  it("uses the shared window clearances for every declared surface kind", () => {
    for (const kind of content.edgeless) expect(surfaceContentLayout(kind), kind).toBe("edgeless");
    for (const kind of content.document) expect(surfaceContentLayout(kind), kind).toBe("chrome-aware");
  });
  it("validates exact Draw and Note cancellation policies", () => {
    expect(fixture.cases.map(({ id }) => id)).toEqual(["draw-canvas2d", "note-ink-canvas"]);
    const [draw, note] = fixture.cases;
    expect(draw).toMatchObject({ appId: "s.draw.drawing@1/*#editor", surfaceKind: "canvas-2d", terminalPolicy: "cancelled-action-discards-draft", artifactAfterCancel: "unchanged" });
    expect(draw.publishedOnCancel).toEqual([{ action: "canvasPointerUp", phase: null, cancelled: true }]);
    expect(note).toMatchObject({ appId: "s.note.note@1/*#editor", surfaceKind: "ink-canvas", terminalPolicy: "cancelled-action-discards-draft", artifactAfterCancel: "unchanged" });
    expect(note.acceptedBeforeCancel.map(({ phase }) => phase)).toEqual(["stream", "stream"]);
    expect(note.publishedOnCancel).toEqual([{ action: "inkApplyEvents", phase: "abort", cancelled: null }]);
    expect(note.blockedAfterCancel).toEqual(["inkApplyEvents:stream", "inkApplyEvents:commit"]);
  });
});
