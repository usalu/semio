/** 🧫️ The shared text-overlay corpus, its schema checked by Ajv and its placement by the DOM's own matrix composition. */
import Ajv from "ajv";
import { diffChars } from "diff";
import { describe, expect, it } from "vitest";
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };
import handoffRetirement from "./🧫️fixtures/handoff-retirement.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { parseTextOverlay, textOverlayCaret, textOverlayCaretSegment, textOverlayCarry, textOverlayOffsetAt, textOverlaySelectionPieces, textOverlaySelection, textOverlayVertical, textOverlayPlacement, TextOverlaySession, type TextOverlay, type TextOverlayEvent } from "../🟦️.ts";

const base = parseTextOverlay(corpus.overlay)!;
type Step = { sync?: unknown; input?: string; chord?: string; escape?: boolean; commit?: boolean; select?: number[] };
type Matrix = readonly number[];
const compose = (m: Matrix, n: Matrix): number[] => [m[0]! * n[0]! + m[2]! * n[1]!, m[1]! * n[0]! + m[3]! * n[1]!, m[0]! * n[2]! + m[2]! * n[3]!, m[1]! * n[2]! + m[3]! * n[3]!, m[0]! * n[4]! + m[2]! * n[5]! + m[4]!, m[1]! * n[4]! + m[3]! * n[5]! + m[5]!];

describe("canvas text overlay", () => {
  it("admits exactly what the schema admits", () => {
    const validate = new Ajv().compile(schema);
    expect(validate(corpus.overlay)).toBe(true);
    for (const broken of [{ ...corpus.overlay, transform: [1, 0, 0, 1, 0] }, { ...corpus.overlay, escape: "keep" }, { ...corpus.overlay, style: undefined }]) {
      expect(validate(broken)).toBe(false);
      expect(parseTextOverlay(broken)).toBeNull();
    }
  });

  it("places the field as the composed camera and layer matrices do", () => {
    for (const row of corpus.placements) {
      const overlay = { ...base, transform: row.transform as unknown as TextOverlay["transform"] };
      const [x, y, zoom] = row.camera as [number, number, number];
      const [width, height] = row.viewport as [number, number];
      const placement = textOverlayPlacement(overlay, { x, y, zoom }, { width, height });
      const reference = compose(compose([1, 0, 0, 1, width / 2, height / 2], [zoom, 0, 0, zoom, -x * zoom, -y * zoom]), row.transform);
      placement.forEach((value, index) => {
        expect(value, row.name).toBeCloseTo(row.expected[index]!, 10);
        expect(value, row.name).toBeCloseTo(reference[index]!, 10);
      });
    }
  });

  it("places caret, pointer, arrows and selection on the engine lines", () => {
    const lines = corpus.layout;
    for (const row of corpus.carets) expect(textOverlayCaret(lines, row.offset)).toMatchObject({ line: row.line, x: row.x });
    for (const row of corpus.points) expect(textOverlayOffsetAt(lines, row.point as [number, number])).toBe(row.offset);
    for (const row of corpus.verticals) expect(textOverlayVertical(lines, row.offset, row.delta, row.goal)).toBe(row.expected);
    for (const row of corpus.selections) expect(textOverlaySelection(lines, row.from, row.to)).toEqual(row.expected);
  });

  it("places caret, pointer and selection along a curved baseline", () => {
    const lines = corpus.curve.lines as unknown as Parameters<typeof textOverlayOffsetAt>[0];
    for (const row of corpus.curve.carets) expect(textOverlayCaretSegment(lines, row.offset)!.flat().map((value) => value + 0)).toEqual(row.segment.flat());
    for (const row of corpus.curve.points) expect(textOverlayOffsetAt(lines, row.point as [number, number])).toBe(row.offset);
    for (const row of corpus.curve.selections) expect(textOverlaySelectionPieces(lines, row.from, row.to).map((piece) => piece.map((corner) => corner.map((value) => value + 0)))).toEqual(row.expected);
    for (const row of corpus.curve.verticals) expect(textOverlayVertical(lines, row.offset, row.delta, row.goal)).toBe(row.expected);
  });

  it("selects the words the platform segmenter finds", () => {
    for (const row of corpus.edits.filter((edit) => edit.steps[0]![0] === "word")) {
      const at = row.steps[0]![1] as number;
      const segment = [...new Intl.Segmenter("en", { granularity: "word" }).segment(row.value)].find((part) => at >= part.index && at < part.index + part.segment.length)!;
      expect([segment.index, segment.index + segment.segment.length]).toEqual(row.selection);
    }
  });

  it("carries an offset across a changed value as the common parts of a character diff place it", () => {
    for (const row of corpus.carries) {
      expect(textOverlayCarry(row.before, row.after, row.offset)).toBe(row.expected);
      const [head] = diffChars(row.before, row.after);
      if (head && !head.added && !head.removed && row.offset <= head.value.length) expect(row.expected).toBe(row.offset);
      const tail = diffChars(row.before, row.after).at(-1)!;
      if (!tail.added && !tail.removed && row.offset >= row.before.length - tail.value.length && row.offset > head!.value.length) expect(row.expected).toBe(row.offset + row.after.length - row.before.length);
    }
  });

  it.each(handoffRetirement)("settles $name", ({ published, handoff, next, commits, open }) => {
    const session = new TextOverlaySession();
    session.sync({ ...base, id: published });
    const events = session.sync(next === null ? null : { ...base, id: next }, handoff ?? undefined);
    expect(events.map(event => [event.action, event.id])).toEqual(commits.map(id => [base.actions.commit, id]));
    expect(session.overlay?.id ?? null).toBe(open);
  });

  it("commits each session exactly once", () => {
    for (const row of corpus.sessions) {
      const session = new TextOverlaySession();
      const events: TextOverlayEvent[] = [];
      for (const step of row.steps as Step[]) {
        if ("sync" in step) events.push(...session.sync(parseTextOverlay(step.sync)));
        else if (step.input !== undefined) events.push(...session.input(step.input));
        else if (step.chord !== undefined) events.push(...session.chord(step.chord));
        else if (step.escape) events.push(...session.escape());
        else if (step.select) session.select(step.select[0]!, step.select[1]!);
        else events.push(...session.commit());
      }
      expect(events, row.name).toEqual(row.expected);
    }
  });
});
