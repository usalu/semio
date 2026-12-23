/** 🧪️ Independent model of the inspector's subject and tile toggles checked against `🧫️fixtures/🔍️inspection.json`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔍️inspection.json";
import step from "../🧫️fixtures/🌊️last-step.json";
import board from "../../../../👀️collapse-view/🧪️tests/🧫️fixtures/👀️collapse-view.json";

const { slots, edges, tiles, rules } = fixture.document as { slots: { id: string; allowedTileIds?: string[] }[]; edges: { id: string }[]; tiles: { id: string }[]; rules: { id: string }[] };

const subject = (selection: string[]) => {
  const picked = slots.filter((slot) => selection.includes(slot.id)).map((slot) => slot.id);
  if (picked.length) return ["slots", ...picked];
  for (const [kind, items] of [["edge", edges], ["tile", tiles], ["rule", rules]] as const) {
    const found = items.find((item) => selection.includes(`${kind}:${item.id}`));
    if (found) return [kind, found.id];
  }
  return ["nothing"];
};

test("the selection names one subject with slots first", () => {
  for (const row of fixture.subjects) expect(subject(row.selection), row.selection.join()).toEqual(row.subject);
});

test("excluding and allowing a tile", () => {
  for (const row of fixture.toggles) {
    const held = slots.filter((slot) => row.ids.includes(slot.id)).map((slot) => tiles.map((tile) => tile.id).filter((id) => !slot.allowedTileIds?.length || slot.allowedTileIds.includes(id)));
    const allowed = held.every((set) => set.includes(row.tile));
    const union = new Set(held.flat());
    if (allowed) union.delete(row.tile);
    else union.add(row.tile);
    expect([allowed, [...union].sort()]).toEqual([row.allowed, row.next]);
  }
});

test("each neighbour row selects the slot at the other end of its edge", () => {
  const ends = fixture.document.edges as { id: string; fromSlotId: string; toSlotId: string }[];
  const [picked] = fixture.neighbourRows.selection;
  const rows = ends.flatMap((edge) => (edge.fromSlotId === picked ? [{ edge: edge.id, selects: edge.toSlotId }] : edge.toSlotId === picked ? [{ edge: edge.id, selects: edge.fromSlotId }] : []));
  expect(rows.sort((a, b) => a.edge.localeCompare(b.edge))).toEqual(fixture.neighbourRows.rows);
});

const meanings = {
  en: ["⚠ Contradiction: no tile fits", "▶ being decided", "≈ narrowed just now", "↶ taken back"],
  de: ["⚠ Widerspruch: keine Kachel passt", "▶ wird entschieden", "≈ gerade eingegrenzt", "↶ zurückgenommen"],
};

test("the last step is said in words for the selected slots", () => {
  const { active, wave, undone, conflict } = step.activity;
  const marked = [(id: string) => id === conflict, (id: string) => id === active, (id: string) => wave.includes(id), (id: string) => undone.includes(id)];
  for (const row of step.rows)
    for (const language of ["en", "de"] as const) {
      const lines = marked.flatMap((holds, index) => {
        const found = row.selection.filter(holds);
        return found.length ? [row.selection.length === 1 ? meanings[language][index] : `${meanings[language][index]}: ${found.join(", ")}`] : [];
      });
      expect(lines.join(" · "), row.selection.join()).toBe(row[language]);
    }
});

test("the highlighted edges are those the wave passes over", () => {
  const { active, wave, conflict } = step.activity;
  const touched = (id: string) => wave.includes(id) || id === active || id === conflict;
  const passed = (fixture.document.edges as { id: string; fromSlotId: string; toSlotId: string }[]).filter((edge) => (wave.includes(edge.fromSlotId) && touched(edge.toSlotId)) || (wave.includes(edge.toSlotId) && touched(edge.fromSlotId)));
  expect(passed.map((edge) => `edge:${edge.id}`)).toEqual(step.waveEdges);
});

test("a contradiction the search has taken back says how many tiles are possible again", () => {
  const { count } = step.rewound.open;
  expect(`⚠ Contradicted, taken back · ${count} possible again`).toBe(step.rewound.en);
  expect(`⚠ Widerspruch, zurückgenommen · wieder ${count} möglich`).toBe(step.rewound.de);
});

test("every sign a caption carries has a legend row", () => {
  const signs = step.legend.map((row) => row.sign).join("") + "∅";
  for (const row of board.cases)
    for (const [id, caption] of Object.entries(row.captions)) {
      const drawn = [...(caption as string).replace(id, "")].filter((character) => /\p{S}/u.test(character));
      for (const character of drawn) expect(signs, `${caption}`).toContain(character);
    }
});
