/** 🧫️ The text-edit corpus checked against jsdiff: what each input case expects is the typed change applied to the committed story. */
import { applyPatch, createPatch, diffChars } from "diff";
import findLast from "lodash/findLast";
import includes from "lodash/includes";
import range from "lodash/range";
import { describe, expect, it } from "vitest";
import corpus from "./🧫️fixtures/🔣️.json" with { type: "json" };

/** 🔭️ The scalars of context a splice carries, `TEXT_SPLICE_CONTEXT_SCALARS` of the framework. */
const CONTEXT = 32;

const lines = (text: string): string => `${[...text].join("\n")}\n`;
const scalars = (patched: string): string => patched.split("\n").join("");

describe("layout text edit corpus", () => {
  it("expects the committed story with the last typed change applied", () => {
    for (const row of corpus.inputs) {
      const adopted = row.revision !== 0 || row.committed === row.base || row.committed === row.value;
      if (adopted) {
        expect(row.story, row.name).toBe(row.input);
        continue;
      }
      const ancestor = diffChars(row.committed, row.value).length <= diffChars(row.committed, row.base).length ? row.value : row.base;
      const patched = applyPatch(lines(row.committed), createPatch("story", lines(ancestor), lines(row.input), "", "", { context: CONTEXT }), { fuzzFactor: 1 });
      expect(patched === false ? null : scalars(patched), row.name).toBe(row.story);
    }
  });
});

type Row = (string | number | null)[];
type Face = { id: string; fontWeight: number | null; italic: boolean | null; fontSize: number | null };

const ruling = (runs: Row[], at: number) => findLast(runs, (run) => (run[0] as number) <= at && at < (run[1] as number));
const faceAt = (runs: Row[], faces: Face[], paragraphs: Record<string, number>, at: number) => {
  const run = ruling(runs, at), face = faces.find((row) => row.id === run?.[3]), paragraph = (run?.[2] as string | null | undefined) ?? "body";
  return { paragraph: run?.[2] ?? null, size: face?.fontSize ?? null, bold: (face?.fontWeight ?? paragraphs[paragraph]!) >= 600, italic: face?.italic ?? false };
};

describe("layout emphasis corpus", () => {
  it("switches one property of every selected byte and leaves everything else", () => {
    for (const row of corpus.emphasis) {
      const before = row.runs as Row[], after = row.expected as Row[], paragraphs = row.paragraphs as Record<string, number>;
      const faces = [...(row.characters as Face[]), ...(row.created as Face[])];
      const key = row.emphasis as "bold" | "italic";
      const selected = range(row.from, row.to);
      const on = !selected.every((at) => faceAt(before, faces, paragraphs, at)[key]);
      for (const at of range(0, 6)) {
        const was = faceAt(before, faces, paragraphs, at);
        expect(faceAt(after, faces, paragraphs, at), `${row.name} at ${at}`).toEqual(selected.includes(at) ? { ...was, [key]: on } : was);
      }
    }
  });

  it("styles exactly the selected bytes of a range case", () => {
    for (const row of corpus.styles) {
      const before = row.runs as Row[], after = row.expected as Row[];
      for (const at of range(0, 6)) {
        const was = ruling(before, at), now = ruling(after, at), inside = at >= row.from && at < row.to;
        expect(now?.[2] ?? null, `${row.name} at ${at}`).toBe(was?.[2] ?? null);
        expect(now?.[3] ?? null, `${row.name} at ${at}`).toBe(inside ? row.style : (was?.[3] ?? null));
      }
    }
  });
});

describe("layout pending face corpus", () => {
  it("keeps a pending range exactly when jsdiff places the change inside it", () => {
    for (const row of corpus.pending) {
      let at = 0, deleted = 0, inserted = 0, first: number | null = null;
      const grown = row.after.length - row.before.length;
      if (grown > 0 && row.before.slice(0, row.caret - grown) + row.after.slice(row.caret - grown, row.caret) + row.before.slice(row.caret - grown) === row.after) {
        first = row.caret - grown;
        inserted = grown;
      } else {
        for (const part of diffChars(row.before, row.after)) {
          if (part.added || part.removed) first ??= at;
          if (part.added) inserted += part.value.length;
          else if (part.removed) deleted += part.value.length;
          if (!part.added) at += part.value.length;
        }
      }
      const inside = first !== null && first >= row.from && first + deleted <= row.to;
      expect(inside ? [row.from, row.to - deleted + inserted] : null, row.name).toEqual(row.expected);
    }
  });
});

describe("layout echo corpus", () => {
  it("adopts exactly the painted stories the field never held", () => {
    for (const row of corpus.echoes) expect(!includes(row.typed, row.painted), row.name).toBe(row.adopts);
  });
});

describe("layout page field tokens corpus", () => {
  it("shows every field as its token and maps offsets behind a token it falls into", () => {
    for (const row of corpus.fields.stories) {
      expect(row.story.replaceAll("\uE000", "⟨#⟩").replaceAll("\uE001", "⟨##⟩"), row.name).toBe(row.shown);
      for (const [shown, story] of row.units as [number, number][]) {
        const whole = row.shown.slice(0, shown).replaceAll("⟨#⟩", "\uE000").replaceAll("⟨##⟩", "\uE001");
        const open = whole.lastIndexOf("⟨");
        expect(open === -1 ? whole.length : open + 1, `${row.name} at ${shown}`).toBe(story);
      }
    }
  });

  it("keeps no half token where jsdiff places a change", () => {
    for (const row of corpus.fields.edits) {
      const rest = row.kept.replaceAll("⟨#⟩", "").replaceAll("⟨##⟩", "");
      expect(/[⟨⟩#]/.test(rest), row.name).toBe(false);
      const touched = diffChars(row.before, row.after).some((part) => part.removed || part.added);
      expect(touched, row.name).toBe(true);
    }
  });
});
