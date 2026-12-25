/** 🧪️ Independent model of the collapse view checked against `🧫️fixtures/👀️collapse-view.json`. */
import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/👀️collapse-view.json";

type Slot = { id: string; pinnedTileId?: string; allowedTileIds?: string[] };
type Run = typeof fixture.run | undefined;
const tiles = fixture.document.tiles.map((tile) => tile.id);

const view = (slot: Slot, run: Run, solved: Record<string, string>) => {
  const found = run ? ((run.assignments as Record<string, string | null>)[slot.id] ?? undefined) : solved[slot.id];
  const tile = slot.pinnedTileId ?? found;
  const open = run ? (run.open as Record<string, { count: number; tiles: string[] }>)[slot.id] : undefined;
  const activity = run?.done ? undefined : run?.activity;
  const authored = slot.pinnedTileId ? [slot.pinnedTileId] : tiles.filter((id) => !slot.allowedTileIds?.length || slot.allowedTileIds.includes(id));
  const conflict = run?.activity.conflict === slot.id;
  const state = conflict ? "contradiction" : tile ? (slot.pinnedTileId ? "pinned" : "collapsed") : slot.allowedTileIds?.length ? "restricted" : "open";
  return {
    id: slot.id,
    state,
    ...(tile && !conflict ? { tile } : {}),
    count: tile ? 1 : (open?.count ?? (conflict ? 0 : authored.length)),
    candidates: tile ? [tile] : (open?.tiles ?? (conflict ? [] : authored)).slice(0, 8),
    ...(activity?.active === slot.id ? { active: true } : {}),
    ...(activity?.wave.includes(slot.id) ? { wave: true } : {}),
    ...(activity?.undone.includes(slot.id) ? { undone: true } : {}),
  };
};

const fit = (text: string, room: number) => ([...text].length <= room ? text : [...text].slice(0, room - 1).join("") + "…");

const caption = (slot: ReturnType<typeof view>) => {
  const signs = [slot.state === "contradiction" && "⚠", slot.active && "▶", slot.wave && "≈", slot.undone && "↶"].filter(Boolean).join("");
  const list = slot.candidates.join(",");
  const body = { pinned: `📌${slot.tile}`, collapsed: `✓${slot.tile}`, contradiction: slot.count === 0 ? "∅" : `↶${slot.count}:${list}`, restricted: `⊂${slot.count}:${list}`, open: `${slot.count}:${list}` }[slot.state]!;
  return fit(`${signs ? `${signs} ` : ""}${slot.id} ${body}`, 40);
};

test("every collapse view case", () => {
  for (const row of fixture.cases) {
    const rewound = (row as { rewound?: object }).rewound;
    const run = row.live ? ({ ...fixture.run, done: (row as { done?: boolean }).done ?? false, open: { ...fixture.run.open, ...rewound } } as typeof fixture.run) : undefined;
    const slots = (fixture.document.slots as Slot[]).map((slot) => view(slot, run, row.solved as Record<string, string>));
    expect(slots, row.name).toEqual(row.slots as never);
    const activity = run?.done ? undefined : run?.activity;
    const wave = new Set(activity?.wave ?? []);
    const touched = (id: string) => wave.has(id) || activity?.active === id || run?.activity.conflict === id;
    expect(fixture.document.edges.filter((edge) => (wave.has(edge.fromSlotId) && touched(edge.toSlotId)) || (wave.has(edge.toSlotId) && touched(edge.fromSlotId))).map((edge) => edge.id), row.name).toEqual(row.waveEdges);
    for (const [id, text] of Object.entries(row.captions)) expect(caption(slots.find((slot) => slot.id === id)!), row.name).toBe(text as string);
  }
});

test("a line never outgrows its room", () => {
  for (const row of fixture.room) expect(fit(row.text, row.room)).toBe(row.cut);
});
