/** 🧪️ Every new acceptance check rejects a broken observation; SQLite states the same rules independently and the editor sources confirm every id in the cases. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import * as THREE from "three";
import * as g from "./wfc-browser-geometry.ts";
import * as w from "./wfc-browser-witness.ts";

const root = new URL("../../../../../../../", import.meta.url).pathname;
const read = (file: string) => JSON.parse(readFileSync(new URL(file, import.meta.url), "utf8"));
const cases = read("./wfc-browser-cases.json");
const schema = read("./wfc-browser-schema.json");
const database = new Database(":memory:");
const holds = (query: string, ...values: (string | number | null)[]) => database.query<{ ok: number | null }, (string | number | null)[]>("SELECT (" + query + ") AS ok").get(...values)!.ok === 1;
const sources = (directory: string): string => readdirSync(decodeURIComponent(root) + directory, { recursive: true, encoding: "utf8" })
  .filter(path => /\.(rs|json|semio)$/u.test(path) && !path.includes("tests"))
  .map(path => readFileSync(decodeURIComponent(root) + directory + "/" + path, "utf8")).join("\n");

const facts = (over: Partial<w.Facts> = {}): w.Facts => ({ key: "1:1", state: "open", count: 3, entropy: 1.459, text: "", ...over });
const run = (over: Partial<w.Run> = {}): w.Run => ({ state: "paused", decided: 4, total: 9, steps: 4, ...over });

describe("cases", () => {
  const validate = new (createRequire(import.meta.url)("ajv"))({ allErrors: true }).compile(schema);
  test("match the schema", () => expect(validate(cases) || validate.errors).toBe(true));
  test("the schema rejects broken cases", () => {
    const broken = (change: (copy: any) => void) => { const copy = structuredClone(cases); change(copy); return validate(copy); };
    expect([
      broken(copy => delete copy.variants[0].inspector.states.contradiction),
      broken(copy => delete copy.variants[1].heading.de),
      broken(copy => (copy.variants[2].workload.floor = 16)),
      broken(copy => (copy.variants[3].history.action = "resizeGrid")),
      broken(copy => (copy.variants[0].inspector.states.pinned.de = "Festgelegt")),
      broken(copy => delete copy.variants[1].keyboard.family),
      broken(copy => (copy.chords.collapse = "enter")),
      broken(copy => (copy.variants[2].layout.kind = "guess")),
      broken(copy => (copy.variants[4].views = [copy.variants[4].views[0]])),
      broken(copy => (copy.steps = [106, 101, 102])),
      broken(copy => copy.variants.pop()),
      broken(copy => delete copy.variants[0].missing),
      broken(copy => (copy.variants[1].excludedNotice.code = "tile-excluded")),
      broken(copy => (copy.variants[1].tree = "cell")),
      broken(copy => (copy.burst = 0)),
      broken(copy => (copy.variants[2].backtrackLimit.kept = [])),
      broken(copy => delete copy.variants[0].unavailable),
      broken(copy => delete copy.variants[4].mirror.open),
      broken(copy => (copy.measure.cancelMs = 500)),
      broken(copy => (copy.measure.edges = [16])),
    ]).toEqual(Array(20).fill(false));
  });
  for (const variant of cases.variants) test(variant.variant + " ids are those of the editor and its examples", () => {
    const code = sources(variant.editor);
    const artifact = sources(variant.editor.split("/").slice(0, -1).join("/"));
    const examples = sources(variant.examples.directory);
    const inspector = variant.inspector;
    const verbs = [variant.history, variant.workload, ...variant.authorForms].map((form: { action: string }) => form.action).concat(variant.keep.verb ?? []);
    const slugs = [inspector.release, inspector.keep, inspector.collapse, variant.keep.key ?? inspector.keep].map(key => key.replace(/\.run$/u, "").split(".").at(-1)!);
    const missing = [
      ...variant.views.flatMap((view: { window: string; surface: string }) => [view.window, view.surface]).filter((id: string) => !artifact.includes('"' + id + '"')),
      ...[inspector.root, inspector.pinnedSummary].filter(id => !code.includes('"' + id + '"')),
      ...verbs.filter((verb: string) => !code.includes('"' + verb + '"')),
      ...Object.values(variant.drag ?? {}).filter(id => !code.includes('"' + id + '"')),
      ...slugs.filter(slug => !code.includes('"' + slug + '"')),
      ...variant.examples.ids.filter((id: string) => !examples.includes('"' + id + '"')),
      ...Object.values(inspector.states as Record<string, w.Text>).flatMap(label => [label.en, label.de]).filter(label => !code.includes(label)),
      ...[variant.handExample, variant.contradictionExample].filter(id => !variant.examples.ids.includes(id)),
    ];
    for (const constant of Object.values(variant.layout.constants) as { file: string; pattern: string }[]) if (!Number.isFinite(Number(new RegExp(constant.pattern, "u").exec(readFileSync(decodeURIComponent(root) + constant.file, "utf8"))?.[1]))) missing.push(constant.pattern);
    const status = variant.graphStatus;
    if (status) missing.push(...[status.line, ...Object.values(status.phases as Record<string, w.Text>).flatMap(label => [label.en, label.de]), ...[status.collapsed, status.pinned, status.slots, status.last, status.decided, ...status.states].flatMap((label: w.Text) => [label.en, label.de])].filter(word => !code.includes(word)));
    expect(missing).toEqual([]);
    expect(sources(variant.editor + "/🎭️modes")).toContain('"fill"');
  });
  for (const variant of cases.variants) test(variant.variant + " notices, tree ids, turn length and limits are those of the editor", () => {
    const code = sources(variant.editor);
    const artifact = sources(variant.editor.split("/").slice(0, -1).join("/"));
    const written = (words: string) => new RegExp('"' + words.replace(/[.*+?^$()|[\]\\]/gu, "\\$&").replace("{n}", "\\{(count|cells)\\}") + '"', "u").test(code);
    expect([variant.missing, variant.excludedNotice].filter((refusal: w.Refusal) => ![refusal.code, refusal.text.en, refusal.text.de].every(written))).toEqual([]);
    if (variant.tree !== "{key}") expect(artifact).toContain('"' + variant.tree.replace("{key}", ""));
    expect(sources(variant.editor + "/🎭️modes")).toMatch(new RegExp("(FILL_VISIBLE_BURST: usize = |fresh >= )" + cases.burst + "\\b", "u"));
    const own = variant.backtrackLimit;
    if (own) {
      expect(variant.examples.ids).toContain(own.example);
      expect(own.forms.filter((form: w.Form) => !code.includes('"' + form.action + '"') || !Object.keys(form.args).every(key => code.includes('"' + key + '"')))).toEqual([]);
      expect([own.words.en, own.words.de].filter(words => !code.includes(words))).toEqual([]);
      const added = own.forms.filter((form: w.Form) => form.action === "create-slot").map((form: w.Form) => form.args.id!);
      expect(added).toEqual(own.kept);
      const example = readFileSync(decodeURIComponent(root) + variant.examples.directory + "/" + readdirSync(decodeURIComponent(root) + variant.examples.directory).find(name => name.endsWith(own.example)) + "/🦀️.rs", "utf8");
      const authored = [...example.matchAll(/(?:\bslot\(|Slot3d \{ id: )"([a-z-]+)"/gu)].map(match => match[1]!);
      expect(authored.length + added.length).toBe(own.total);
      expect(added.every(id => authored.every(other => id < other))).toBe(true);
    }
    if (!variant.graph) expect(holds("? >= ? * ? * 2", variant.workload.floor, cases.burst, cases.maxSteps)).toBe(true);
    if (variant.selectionLimit) {
      expect(code).toContain('"' + variant.selectionLimit.code + '"');
      expect(code.replaceAll("_", "")).toContain("BATCHCELLLIMIT: usize = " + String(variant.selectionLimit.cells));
    }
  });
});

describe("running solve", () => {
  for (const variant of cases.variants) test(variant.variant + " follow, legend and measure words are those of the editor", () => {
    const code = sources(variant.editor);
    const words = [variant.unavailable, variant.legend, ...Object.values((variant.mirror ?? {}) as w.Mirror)].filter(Boolean).flatMap((label: w.Text) => [label.en, label.de]).map(label => label.replace("{n}", "").replace(/[:⊂\s]+$/u, ""));
    expect(words.filter(word => !code.includes(word))).toEqual([]);
    if (variant.measure?.slots) expect(sources(variant.editor.split("/").slice(0, -1).join("/")).replaceAll("_", "")).toContain("MAXWFC3DSLOTS: usize = " + String(variant.measure.slots));
  });
  const sight = (over: Partial<w.Sight> = {}): w.Sight => ({ key: "a", text: "Candidates 3", state: "open", count: 3, board: "p1", ...over });
  test("the section changes twice with the selection kept", () => {
    const table = [[sight({ text: "b" }), sight({ text: "c" })], [sight({ text: "b" })], [sight({ text: "idle" }), sight({ text: "c" })], [sight({ text: "b" }), sight({ text: "b" })], [sight({ text: "b" }), sight({ text: "c", key: "d" })], [sight({ text: "b" }), sight({ text: "" })]];
    expect(table.map(samples => w.inspectorFollowed("idle", samples, "a"))).toEqual([true, false, false, false, false, false]);
    expect(table.slice(0, 4).map(samples => w.inspectorFollowed("idle", samples, "a"))).toEqual(table.slice(0, 4).map(samples => holds("(SELECT count(*) FROM (SELECT value, lag(value, 1, 'idle') OVER (ORDER BY key) AS earlier FROM json_each(?1)) WHERE value<>earlier)>=2", JSON.stringify(samples.map(row => row.text)))));
  });
  test("graph text and board repaint match the inspected state", () => {
    const [wfc2d, wfc3d] = [cases.variants[2].mirror, cases.variants[4].mirror];
    expect([
      w.mirrored(sight({ board: "▶ a 3:x,y,z" }), wfc2d, "en"), w.mirrored(sight({ board: "a 13:x" }), wfc2d, "en"), w.mirrored(sight({ board: "a ✓x", state: "collapsed", count: 1 }), wfc2d, "en"),
      w.mirrored(sight({ board: "a · Candidates: 3" }), wfc3d, "en"), w.mirrored(sight({ board: "a · Kandidaten: 3" }), wfc3d, "de"), w.mirrored(sight({ board: "a · Candidates: 2" }), wfc3d, "en"), w.mirrored(sight({ board: null }), wfc3d, "en"),
    ]).toEqual([true, false, true, true, true, false, false]);
    expect([w.boardRepainted([sight(), sight({ state: "collapsed", count: 1, board: "p2" })]), w.boardRepainted([sight(), sight({ state: "collapsed", count: 1 })]), w.boardRepainted([sight(), sight()]), w.boardRepainted([sight()])]).toEqual([true, false, true, false]);
    expect([w.sectionStays("i", "f", "f"), w.sectionStays("i", "f", "i"), w.sectionStays("i", "i", "i"), w.sectionGone("i", "r", "i"), w.sectionGone("i", "r", "r"), w.sectionGone("i", "i", "i")]).toEqual([true, false, false, true, false, false]);
  });
  test("contradiction words go with their count", () => {
    const agree: [string[], string[], number | null][] = [
      [["⚠ contradicted, taken back · 2 possible again"], ["Contradicted, taken back · 2 possible again"], 2], [["Widerspruch, zurückgenommen · wieder 3 möglich"], [], 3], [["⚠ no tile fits"], ["Contradiction: no candidate left"], 0], [["↶ taken back"], [], 4],
    ];
    const clash: [string[], string[], number | null][] = [
      [["⚠ contradicted, taken back · 0 possible again"], [], 0], [["Contradicted, taken back"], [], 2], [["⚠ no colour fits"], [], 2], [["⚠ keine Kachel passt · 2 wieder möglich"], [], 0], [["contradicted, taken back · 2 possible again"], ["Contradicted, taken back · 1 possible again"], 2],
    ];
    expect(agree.map(row => w.countWordsAgree(...row))).toEqual(agree.map(() => true));
    expect(clash.map(row => w.countWordsAgree(...row))).toEqual(clash.map(() => false));
  });
  test("legend, names, unavailable candidates, step cost and cancel", () => {
    const row = (id: string, label: string): w.Row => ({ id, label, text: label, selected: false });
    const legend = [row("p/summary", "Reading the grid"), ...[1, 2, 3, 4, 5].map(index => row("p/legend." + index, "shape"))];
    const title = cases.variants[3].legend;
    expect([w.legendShown(legend, title, "en"), w.legendShown(legend, title, "de"), w.legendShown(legend.slice(0, 3), title, "en")]).toEqual([true, false, false]);
    expect([w.namesShown(["a · 3", "b ✓x"], ["a", "b"]), w.namesShown(["· 3"], ["a"]), w.namesShown(["a"], [])]).toEqual([true, false, false]);
    const words = cases.variants[0].unavailable;
    const listed = [row("p/candidate.1", "Excluded by restriction")];
    expect([w.unavailableShown(listed, words, false, "en"), w.unavailableShown(listed, words, true, "en"), w.unavailableShown(listed, words, false, "de")]).toEqual([true, false, false]);
    const traffic: w.Traffic[] = [{ at: 1, out: true, bytes: 9 }, { at: 11, out: true, bytes: 10 }, { at: 20, out: false, bytes: 100 }, { at: 30, out: false, bytes: 50 }, { at: 99, out: false, bytes: 7 }];
    expect(w.stepCost(traffic, 10, 45)).toEqual({ bytesOut: 10, bytesIn: 150, guestMs: 19, pageMs: 15 });
    expect(holds("(SELECT sum(value->>'bytes') FROM json_each(?1) WHERE value->>'at' BETWEEN 10 AND 45 AND value->>'out'=0)=150", JSON.stringify(traffic))).toBe(true);
    expect([w.stepCost(traffic, 40, 45), w.cancelPrompt(200, 200), w.cancelPrompt(201, 200), w.cancelPrompt(null, 200)]).toEqual([null, true, false, false]);
  });
});

describe("visible text", () => {
  const states = cases.variants[0].inspector.states;
  const heading = cases.variants[0].heading;
  const keys = cases.variants[0].inspector.keys;
  const rows = (name: string, state: string, count: string, entropy: string): w.Row[] => [
    { id: "p/wfc-bitmap-inspector.identity", label: name, text: name, selected: false },
    { id: "p/wfc-bitmap-inspector.state", label: "State", text: "State " + state, selected: false },
    { id: "p/wfc-bitmap-inspector.count", label: "Candidate colours left", text: "Candidate colours left " + count, selected: false },
    { id: "p/wfc-bitmap-inspector.entropy", label: "Entropy", text: "Entropy " + entropy, selected: false },
  ];
  test("reads identity, state, domain and entropy in either language", () => {
    expect(w.slotFacts(rows("Pixel (2, 7)", "Open", "3", "1.585"), heading, keys, states, "en")).toMatchObject({ key: "2:7", state: "open", count: 3, entropy: 1.585 });
    expect(w.slotFacts(rows("Pixel (2, 7)", "Angeheftet", "1", "0.000"), heading, keys, states, "de")).toMatchObject({ state: "pinned", count: 1, entropy: 0 });
  });
  test("rejects a missing, untranslated or ambiguous statement", () => {
    expect([
      w.slotFacts(rows("2 pixels", "Open", "3", "1.585"), heading, keys, states, "en"),
      w.slotFacts(rows("Pixel (2, 7)", "Open", "3", "1.585"), heading, keys, states, "de"),
      w.slotFacts(rows("Pixel (2, 7)", "Open Pinned", "3", "1.585"), heading, keys, states, "en"),
      w.slotFacts(rows("Pixel (2, 7)", "Open", "many", "1.585"), heading, keys, states, "en"),
      w.slotFacts(rows("Pixel (2, 7)", "Open", "3", "-"), heading, keys, states, "en"),
      w.slotFacts(rows("Pixel (2, 7)", "Open", "3", "1.585").slice(0, 3), heading, keys, states, "en"),
    ]).toEqual(Array(6).fill(null));
    expect([w.labelShown("Offen", states.open, "de"), w.labelShown("Open · Offen", states.open, "de"), w.labelShown("Open", states.open, "de")]).toEqual([true, false, false]);
  });
  test("keys rows only at a separator and reads counts and ratios", () => {
    const list = [{ id: "a/x.state", label: "", text: "", selected: false }, { id: "a/12:1", label: "", text: "", selected: false }];
    expect([w.rowByKey(list, "state")?.id, w.rowByKey(list, "tate"), w.rowByKey(list, "2:1")]).toEqual(["a/x.state", null, null]);
    expect([w.firstInteger(" 3 / 0"), w.firstInteger("none"), w.ratio("Decided cells: 4/9"), w.ratio("Decided cells")]).toEqual([3, null, { decided: 4, total: 9 }, null]);
  });
});

describe("hand collapse", () => {
  test("partial, full and release agree with SQLite and reject broken results", () => {
    const restrict = facts({ state: "restricted", count: 2 });
    const pin = facts({ state: "pinned", count: 1, entropy: 0 });
    const table: ["restrict" | "pin" | "release", w.Facts, w.Facts, number, number][] = [
      ["restrict", facts(), restrict, 2, 2], ["restrict", facts(), facts(), 2, 2], ["restrict", facts(), facts({ state: "restricted", count: 1 }), 2, 2], ["restrict", facts(), restrict, 2, 3], ["restrict", facts(), facts({ key: "0:0", state: "restricted", count: 2 }), 2, 2],
      ["pin", facts(), pin, 2, 3], ["pin", facts(), pin, 2, 2], ["pin", facts(), facts({ state: "pinned", count: 2, entropy: 0 }), 2, 3], ["pin", facts(), facts({ state: "open", count: 1, entropy: 0 }), 2, 3], ["pin", facts(), facts({ state: "pinned", count: 1 }), 2, 3],
      ["release", pin, facts(), 3, 2], ["release", pin, facts(), 3, 3], ["release", pin, pin, 3, 2], ["release", restrict, facts(), 2, 2], ["release", restrict, restrict, 2, 2],
    ];
    for (const [kind, before, after, was, is] of table) {
      const rule = kind === "restrict" ? "?4=?5 AND ?6=?7-1 AND ?8='restricted' AND ?10=?9" : kind === "pin" ? "?4=?5 AND ?8='pinned' AND ?6=1 AND ?11=0 AND ?10=?9+1 AND ?7>0" : "?4=?5 AND ?8='open' AND ?6>1 AND ?6>=?7 AND ?11>0 AND ?10=?9-(?12='pinned')";
      const oracle = holds("?1 IS NOT NULL AND ?12 IS NOT NULL AND " + rule, kind, 0, 0, before.key, after.key, after.count, before.count, after.state, was, is, after.entropy, before.state);
      expect([kind, after, w.handEffect(kind, before, after, was, is)]).toEqual([kind, after, oracle]);
    }
    expect([w.handEffect("pin", facts(), null, 2, 3), w.handEffect("pin", facts(), pin, null, 3)]).toEqual([false, false]);
  });
  test("collapse selected collapses the selection and nothing else", () => {
    expect([facts({ state: "collapsed", count: 1, entropy: 0 }), facts(), facts({ state: "open", count: 1, entropy: 0 }), null].map(w.collapsedByHand)).toEqual([true, false, false, false]);
    const table: [w.Facts, w.Facts, number, number][] = [[facts(), facts(), 2, 3], [facts(), facts({ count: 2 }), 2, 3], [facts(), facts({ state: "pinned", count: 1 }), 2, 3], [facts(), facts(), 2, 9], [facts(), facts(), 2, 1], [facts(), facts({ key: "0:0" }), 2, 3], [facts(), facts({ count: 4 }), 2, 3]];
    expect(table.map(([before, after, was, is]) => w.outsideUnchanged(before, after, was, is, 1))).toEqual(table.map(([before, after, was, is]) => holds("?1=?2 AND ?3=?4 AND ?6<=?5 AND ?8-?7 BETWEEN 0 AND 1", before.key, after.key, before.state, after.state, before.count, after.count, was, is)));
  });
  test("keeping the preview pins no more than was decided", () => {
    const table: [number, number, number][] = [[2, 9, 9], [2, 2, 9], [2, 1, 9], [2, 10, 9], [2, 8, 9]];
    expect(table.map(row => w.keptPreview(...row))).toEqual(table.map(row => holds("?2>?1 AND ?2=?3", ...row)));
    expect(w.keptPreview(2, null, 9)).toBe(false);
    expect([w.workloadShown(384, [24, 16]), w.workloadShown(383, [24, 16]), w.workloadShown(1, [])]).toEqual([true, false, false]);
  });
  test("a contradiction is visible at the slot and leaves it on recovery", () => {
    const broken = facts({ state: "contradiction", count: 0 });
    expect([broken, facts(), null].map(w.contradictionShown)).toEqual([true, false, false]);
    expect([w.contradictionRecovered(broken, facts()), w.contradictionRecovered(broken, broken), w.contradictionRecovered(broken, facts({ key: "0:0" })), w.contradictionRecovered(facts(), facts()), w.contradictionRecovered(broken, null)]).toEqual([true, false, false, false, false]);
  });
});

describe("selection and history", () => {
  test("a view must newly show the selected slot", () => {
    expect([w.selectionShown([], ["1:1"], "1:1"), w.selectionShown(["1:1"], ["1:1"], "1:1"), w.selectionShown([], ["slot:a"], "a"), w.selectionShown("x", "y", "a"), w.selectionShown("x", "x", "a"), w.selectionShown("x", null, "a"), w.selectionShown("x", [], "a")]).toEqual([true, false, false, true, false, false, false]);
  });
  test("undo restores and redo reapplies, agreeing with SQLite", () => {
    const table: (string | null)[][] = [["a", "b", "a", "b"], ["a", "a", "a", "a"], ["a", "b", "b", "b"], ["a", "b", "a", "a"], [null, "b", null, "b"], ["a", "b", null, "b"]];
    expect(table.map(row => w.undoRedo(row[0]!, row[1]!, row[2]!, row[3]!))).toEqual(table.map(row => holds("?2<>?1 AND ?3=?1 AND ?4=?2", ...row)));
  });
});

describe("live solving", () => {
  const sample = (decided: number, steps: number, picture: string | null, total = 9): w.Sample => ({ decided, steps, picture, total });
  const oracle = (samples: w.Sample[]) => {
    database.run("CREATE TABLE IF NOT EXISTS s(n INTEGER, decided INTEGER, total INTEGER, steps INTEGER, picture TEXT)");
    database.run("DELETE FROM s");
    samples.forEach((row, index) => database.run("INSERT INTO s VALUES (?,?,?,?,?)", [index, row.decided, row.total, row.steps, row.picture]));
    return holds("(SELECT count(*)>=3 AND count(picture)=count(*) AND min(total)=max(total) FROM s) AND (SELECT decided FROM s ORDER BY n DESC LIMIT 1)>(SELECT decided FROM s ORDER BY n LIMIT 1) AND NOT EXISTS(SELECT 1 FROM s a JOIN s b ON b.n=a.n+1 WHERE b.steps<=a.steps OR (b.decided<>a.decided AND b.picture=a.picture))");
  };
  test("open slots fall and each deciding step repaints", () => {
    const table = [
      [sample(1, 1, "a"), sample(2, 2, "b"), sample(3, 3, "c")], [sample(1, 1, "a"), sample(1, 2, "a"), sample(3, 3, "c")],
      [sample(1, 1, "a"), sample(2, 2, "a"), sample(3, 3, "c")], [sample(1, 1, "a"), sample(1, 2, "b"), sample(1, 3, "c")],
      [sample(1, 1, "a"), sample(2, 2, "b")], [sample(1, 1, "a"), sample(2, 2, null), sample(3, 3, "c")],
      [sample(1, 1, "a"), sample(2, 1, "b"), sample(3, 3, "c")], [sample(1, 1, "a"), sample(2, 2, "b"), sample(3, 3, "c", 10)],
    ];
    expect(table.map(w.liveSteps)).toEqual(table.map(oracle));
    expect(table.map(w.liveSteps)).toEqual([true, true, false, false, false, false, false, false]);
  });
  test("pause holds, step advances once, resume continues", () => {
    const pairs: [w.Run, w.Run][] = [[run(), run()], [run(), run({ steps: 5 })], [run(), run({ decided: 5 })], [run(), run({ state: "running", steps: 6 })], [run({ decided: 9 }), run({ decided: 9 })], [run(), run({ state: "aborted", steps: 6 })], [run(), run({ steps: 6 })]];
    const values = ([a, b]: [w.Run, w.Run]) => [a.state, b.state, a.steps, b.steps, a.decided, b.decided, a.total] as const;
    expect(pairs.map(pair => w.heldPause(...pair))).toEqual(pairs.map(pair => holds("?1='paused' AND ?2='paused' AND ?3=?4 AND ?5=?6 AND ?5<?7", ...values(pair))));
    expect(pairs.map(pair => w.singleStep(...pair))).toEqual(pairs.map(pair => holds("?1='paused' AND ?2='paused' AND ?4=?3+1 AND ?5<=?7 AND ?6<=?7", ...values(pair))));
    expect(pairs.map(pair => w.resumed(...pair))).toEqual(pairs.map(pair => holds("?1='paused' AND ?2 NOT IN ('paused','aborted') AND ?4>?3 AND ?5<=?7 AND ?6<=?7", ...values(pair))));
  });
  test("cancel leaves preview and document untouched", () => {
    const still: w.Still = { picture: "p", summary: "s", edits: 3 };
    expect([
      w.cancelledCleanly(run({ state: "aborted" }), still, still), w.cancelledCleanly(run(), still, still), w.cancelledCleanly(null, still, still),
      w.cancelledCleanly(run({ state: "aborted" }), still, { ...still, picture: "q" }), w.cancelledCleanly(run({ state: "aborted" }), still, { ...still, summary: "t" }), w.cancelledCleanly(run({ state: "aborted" }), still, { ...still, edits: 4 }),
      w.cancelledCleanly(run({ state: "aborted" }), { ...still, picture: null }, { ...still, picture: null }),
    ]).toEqual([true, false, false, false, false, false, false]);
  });
  test("run states are read in either language", () => {
    expect(["Paused · x (1/1)", "Pausiert", "Complete, ready to finalize", "?"].map(status => w.runState(status, cases.runStates))).toEqual(["paused", "paused", "ready", "other"]);
  });
});

describe("multi selection and keyboard", () => {
  test("counts, select all and additive selection reject partial results", () => {
    const counts: [string | null, number][] = [["4", 4], ["3", 4], ["1", 1], [null, 4], ["5", 4]];
    expect(counts.map(row => w.selectedCount(...row))).toEqual(counts.map(([shown, expected]) => holds("?1 IS NOT NULL AND ?2>1 AND CAST(?1 AS INTEGER)=?2", shown, expected)));
    expect([w.selectedAll("64", 64, 3), w.selectedAll("61", 64, 3), w.selectedAll("60", 64, 3), w.selectedAll(null, 64, 0)]).toEqual([true, true, false, false]);
    expect([w.additionShown([], ["a", "b"], ["a", "b"]), w.additionShown(["a"], ["b"], ["a", "b"]), w.additionShown("x", "y", ["a"]), w.additionShown("x", "x", ["a"]), w.additionShown("x", null, ["a"]), w.additionShown([], ["a"], ["a"])]).toEqual([true, false, true, false, false, false]);
  });
  test("a scoped collapse changes the selection and nothing else", () => {
    const done = (key: string, state: w.SlotState = "collapsed") => facts({ key, state, count: 1, entropy: 0 });
    const selected = [done("a"), done("b", "decided")];
    const outside: [w.Facts, w.Facts][] = [[facts({ key: "c" }), facts({ key: "c", count: 2 })]];
    expect(w.onlySelectedChanged(selected, outside, 2, 2, [])).toBe(true);
    expect([
      w.onlySelectedChanged([done("a"), facts({ key: "b" })], outside, 2, 2, null), w.onlySelectedChanged([done("a")], outside, 2, 2, null), w.onlySelectedChanged(selected, [], 2, 2, null),
      w.onlySelectedChanged(selected, outside, 2, 4, null), w.onlySelectedChanged(selected, outside, 2, 1, null), w.onlySelectedChanged(selected, outside, 2, 2, ["a"]),
      w.onlySelectedChanged(selected, [[facts({ key: "c" }), done("c")]], 2, 2, null), w.onlySelectedChanged(selected, outside, null, 2, null),
    ]).toEqual(Array(8).fill(false));
  });
});

describe("refusals, panel sync and large documents", () => {
  const refusal: w.Refusal = cases.variants[1].excludedNotice;
  const told = (locale: w.Locale): w.Notice => ({ code: refusal.code, text: refusal.text[locale].replace("{n}", "1") });
  const same: w.Still = { picture: "p", summary: "s", edits: 1 };
  const held = facts({ state: "pinned", count: 1, entropy: 0, text: "State Pinned" });
  test("a refusal is told by its code in the requested language", () => {
    expect([w.refusalShown(told("de"), refusal, "de"), w.refusalShown(told("de"), refusal, "en"), w.refusalShown(null, refusal, "en"), w.refusalShown({ ...told("en"), code: "a.b.c" }, refusal, "en")]).toEqual([true, false, false, false]);
  });
  test("collapsing nothing starts no run and changes nothing", () => {
    expect(w.refusedEmpty(told("en"), refusal, "en", "r1", "r1", same, same)).toBe(true);
    expect([w.refusedEmpty(null, refusal, "en", "r1", "r1", same, same), w.refusedEmpty(told("en"), refusal, "en", "r1", "r2", same, same), w.refusedEmpty(told("en"), refusal, "en", "r1", "r1", same, { ...same, edits: 2 })]).toEqual([false, false, false]);
  });
  test("an excluded tile never replaces the pin", () => {
    expect([w.excludedPinRefused(held, held, 1, 1, true, told("en"), refusal, "en"), w.excludedPinRefused(held, held, 1, 1, false, null, refusal, "en")]).toEqual([true, true]);
    expect([
      w.excludedPinRefused(held, held, 1, 1, true, null, refusal, "en"), w.excludedPinRefused(held, held, 1, 1, true, told("de"), refusal, "en"), w.excludedPinRefused(held, { ...held, text: "other" }, 1, 1, false, null, refusal, "en"),
      w.excludedPinRefused(held, held, 1, 2, false, null, refusal, "en"), w.excludedPinRefused(facts(), facts(), 1, 1, false, null, refusal, "en"), w.excludedPinRefused(held, null, 1, 1, false, null, refusal, "en"),
    ]).toEqual(Array(6).fill(false));
  });
  test("one excluded target refuses the whole edit and is counted", () => {
    const before = [held, facts({ key: "2:2" })];
    const counted: w.Refusal = cases.variants[3].excludedNotice;
    const notice: w.Notice = { code: counted.code, text: counted.text.en.replace("{n}", "1") };
    const refused = (after: (w.Facts | null)[], pins: number, offered: boolean, shown: w.Notice | null, affected = 1) => w.excludedBatchRefused(before, after, 1, pins, offered, shown, counted, "en", affected);
    expect([refused(before, 1, true, notice), refused(before, 1, false, null)]).toEqual([true, true]);
    expect([
      refused([held, { ...before[1]!, state: "pinned" }], 2, true, notice), refused(before, 1, true, null), refused(before, 1, true, notice, 2),
      refused(before, 1, true, { ...notice, code: "a.b.c" }), refused([held, null], 1, false, null), w.excludedBatchRefused([held], [held], 1, 1, false, null, counted, "en", 1),
    ]).toEqual(Array(6).fill(false));
  });
  test("a run stopped at the backtrack limit keeps what it decided and says why", () => {
    const words = cases.variants[2].backtrackLimit.words;
    const kept = [facts({ key: "a", state: "collapsed", count: 1, entropy: 0 })];
    const stopped = run({ state: "finalized", decided: 2, total: 5 });
    expect(w.keptAtBacktrackLimit(stopped, kept, 5, "x " + words.de, words, "de")).toBe(true);
    expect([
      w.keptAtBacktrackLimit(null, kept, 5, words.en, words, "en"), w.keptAtBacktrackLimit({ ...stopped, state: "aborted" }, kept, 5, words.en, words, "en"),
      w.keptAtBacktrackLimit({ ...stopped, decided: 5 }, kept, 5, words.en, words, "en"), w.keptAtBacktrackLimit(stopped, [facts()], 5, words.en, words, "en"),
      w.keptAtBacktrackLimit(stopped, [], 5, words.en, words, "en"), w.keptAtBacktrackLimit(stopped, kept, 5, words.de, words, "en"), w.keptAtBacktrackLimit(stopped, kept, 4, words.en, words, "en"),
    ]).toEqual(Array(7).fill(false));
  });
  test("the panel row of the slot itself is selected", () => {
    const at = (id: string, selected: boolean): w.Row[] => [{ id, label: id, text: id, selected }];
    const cases_: [w.Row[], string][] = [[at("p/cell:1:2", true), "cell:1:2"], [at("p/cell:1:2", false), "cell:1:2"], [at("p/cell:11:2", true), "cell:1:2"], [at("p/1:2", true), "1:2"]];
    for (const [rows, id] of cases_) expect(w.treeSynced(rows, id)).toBe(holds("? = 1 AND (? = ? OR ? LIKE '%/' || ?)", Number(rows[0]!.selected), rows[0]!.id, id, rows[0]!.id, id));
    expect(cases_.map(([rows, id]) => w.treeSynced(rows, id))).toEqual([true, false, false, true]);
  });
  test("select all above the batch limit is refused, not truncated", () => {
    const limit = cases.variants[3].selectionLimit;
    const over: w.Notice = { code: limit.code, text: "" };
    expect([w.largeSelection("1536", 1536, 0, limit, null), w.largeSelection(null, 3072, 0, limit, over), w.largeSelection("3072", 3072, 0, null, null)]).toEqual([true, true, true]);
    expect([w.largeSelection("2048", 3072, 0, limit, null), w.largeSelection(null, 1536, 0, limit, over), w.largeSelection("1000", 1536, 0, null, null)]).toEqual([false, false, false]);
  });
});

describe("wording, live graph and reload", () => {
  const row = (id: string, text: string): w.Row => ({ id, label: text, text, selected: false });
  const states = cases.variants[1].inspector.states;
  test("only the solver may be said to have decided", () => {
    expect(w.wordingViolations([row("p/x.state", "Zustand Angeheftet"), row("p/x.state", "Zustand Durch die Regeln festgelegt"), row("p/x.decided", "Festgelegt 4/9"), row("p/x.hand", "Angeheftet 2")], states)).toEqual([]);
    const bad = [row("p/x.toggle", "Ausschliessen"), row("p/x.state", "Zustand Festgelegt"), row("p/x.release", "Festlegungen lösen"), row("p/x.hand", "Fixiert 2")];
    expect(w.wordingViolations(bad, states)).toEqual(bad.map(item => item.text));
    const pins = /candidate\.[^./]+\.pin$/u;
    const label = cases.variants[0].inspector.pinLabel;
    expect([w.pinWording([row("p/candidate.a.pin", "a Anheften")], pins, label, "de"), w.pinWording([row("p/candidate.a.pin", "a Festlegen")], pins, label, "de"), w.pinWording([], pins, label, "de")]).toEqual([true, false, false]);
  });
  test("the graph window badges and repaints during a run", () => {
    const at = (decided: number, id: string, status: string, nodes: string): w.GraphSample => ({ decided, status: { [id]: { status } }, nodes, line: "" });
    const good = [at(1, "slot:a", "computing", "1"), at(2, "b", "queued", "2"), at(3, "b", "computing", "3")];
    expect(w.graphRunShown(good, ["a", "b"])).toBe(true);
    expect([good.slice(0, 2), good.map(sample => ({ ...sample, status: null })), good.map(sample => ({ ...sample, nodes: "same" })), good.map(sample => ({ ...sample, nodes: "" }))].map(samples => w.graphRunShown(samples, ["a", "b"]))).toEqual([false, false, false, false]);
    expect(w.graphRunShown(good, ["a"])).toBe(false);
    expect([w.graphRunCleared(null), w.graphRunCleared({ a: { status: "error" } }), w.graphRunCleared({ a: { status: "computing" } })]).toEqual([true, true, false]);
  });
  const words = cases.variants[4].graphStatus;
  const line = (text: string, locale: w.Locale = "en") => w.runLine(text, words, locale);
  const stated = (phase: string, collapsed: number, pinned: number, total: number, last = "") => phase + " · Collapsed: " + collapsed + " · Pinned: " + pinned + " · Slots: " + total + last;
  test("the status line is read in one language and follows the run", () => {
    expect(line(stated("Paused", 3, 1, 8, " · last: bay-1"))).toEqual({ phase: "paused", collapsed: 3, pinned: 1, total: 8, last: "bay-1" });
    expect(line("Kein Lauf · Kollabiert: 0 · Angeheftet: 2 · Slots: 8", "de")).toEqual({ phase: "idle", collapsed: 0, pinned: 2, total: 8, last: null });
    expect([line(stated("Paused", 3, 0, 8), "de"), line(stated("Halted", 3, 0, 8)), line("Paused · 3/8 slots collapsed"), line("")]).toEqual([null, null, null, null]);
    const slots = ["a", "b", "c"];
    const run = (...counts: number[]) => counts.map(count => line(stated("Paused", count, 0, 3, " · last: a")));
    expect([run(1, 2, 3), run(1, 1, 1), run(2, 1, 3), run(1, 2), [...run(1, 2), null], [...run(1, 2), line(stated("Solving", 3, 0, 3))]].map(lines => w.runLinesFollow(lines, slots))).toEqual([true, false, false, false, false, false]);
    expect(w.runLinesFollow(run(1, 2, 3), ["a", "b"])).toBe(false);
  });
  test("graph nodes say their state, show a contradiction and count the solver only", () => {
    const nodes = (value: Record<string, string>) => JSON.stringify(value);
    const said = (value: Record<string, string>) => w.nodesStated(nodes(value), ["a", "b"], words.states, words.decided, "en");
    expect([said({ a: "a · Candidates: 3", b: "▶ b · Collapsed: t · just decided" }), said({ a: "a", b: "b · Collapsed: t · just decided" }), said({ a: "a · Kandidaten: 3", b: "b · Kollabiert: t · gerade entschieden" }), said({ a: "a · Candidates: 3", b: "b · Candidates: 2" }), w.nodesStated("", [], words.states, words.decided, "en")]).toEqual([true, false, false, false, false]);
    const sample: w.GraphSample = { decided: 0, status: { a: { status: "error", message: "No candidate is left." } }, nodes: nodes({ a: "a · Contradiction" }), line: "" };
    const broken = line(stated("Contradiction", 1, 0, 2));
    expect([
      w.graphContradiction(sample, broken, words.contradiction, "en"), w.graphContradiction(sample, line(stated("Paused", 1, 0, 2)), words.contradiction, "en"), w.graphContradiction({ ...sample, status: null }, broken, words.contradiction, "en"),
      w.graphContradiction({ ...sample, status: { a: { status: "error" } } }, broken, words.contradiction, "en"), w.graphContradiction({ ...sample, nodes: nodes({ a: "a" }) }, broken, words.contradiction, "en"),
    ]).toEqual([true, false, false, false, false]);
    const graph = nodes({ a: "a · 📌 Angeheftet: t", b: "b · Kollabiert: t" });
    const count = (collapsed: number, pinned: number) => w.countsSolverOnly(line("Fertig · Kollabiert: " + collapsed + " · Angeheftet: " + pinned + " · Slots: 2", "de"), graph, words.collapsed, words.pinned, "de");
    expect([count(1, 1), count(2, 1), count(1, 0), w.countsSolverOnly(null, graph, words.collapsed, words.pinned, "de")]).toEqual([true, false, false, false]);
  });
  test("reload, tiles, dismiss and refill reject lost or unchanged state", () => {
    const tile = row("p/tile:scenario-tile", "Scenario Weight 2");
    expect([w.tileRow([tile], "scenario-tile", "Scenario"), w.tileRow([tile], "tile", "Scenario"), w.tileRow([tile], "scenario-tile", "Other")]).toEqual([tile, null, null]);
    expect([w.tileRestored(tile, tile), w.tileRestored(tile, { ...tile, text: "Scenario Weight 1" }), w.tileRestored(tile, null)]).toEqual([true, false, false]);
    const histories: [string[], string[]][] = [[["a", "b"], ["a", "b", "c"]], [["a", "b"], ["a"]], [["a"], ["b"]], [[], ["a"]]];
    expect(histories.map(pair => w.historyRestored(...pair))).toEqual([true, false, false, false]);
    expect([w.reloadedSame(["s", "p"], ["s", "p"]), w.reloadedSame(["s", "p"], ["s", "q"]), w.reloadedSame(["s", null], ["s", null]), w.reloadedSame([], [])]).toEqual([true, false, false, false]);
    expect([w.dismissedKeepsPreview(true, "p", "p"), w.dismissedKeepsPreview(false, "p", "p"), w.dismissedKeepsPreview(true, "p", "q"), w.dismissedKeepsPreview(true, null, null)]).toEqual([true, false, false, false]);
    expect([w.refilled("a", "b", "c"), w.refilled("a", "a", "c"), w.refilled("a", "b", "b"), w.refilled("a", null, "c")]).toEqual([true, false, false, false]);
  });
});

describe("derived values", () => {
  const box = { width: 640, height: 480 };
  test("3D points are those three.js projects", () => {
    const camera = g.gridCamera([6, 6, 5], 1.9, 2.5);
    const third = new THREE.PerspectiveCamera(45, box.width / box.height, 0.1, 1000);
    third.up.set(0, 0, 1);
    third.position.set(...camera.position);
    third.lookAt(...camera.target);
    third.updateMatrixWorld();
    for (const point of [[0.5, 0.5, 5], [5, 1, 5], [3, 3, 2.5]] as g.Vector[]) {
      const oracle = new THREE.Vector3(...point).project(third);
      const own = g.project(point, camera.position, camera.target, 45, box)!;
      expect(own.x).toBeCloseTo(((oracle.x + 1) / 2) * box.width, 6);
      expect(own.y).toBeCloseTo(((1 - oracle.y) / 2) * box.height, 6);
    }
    expect(g.project([100, -100, 80], camera.position, camera.target, 45, box)).toBeNull();
    const lids = g.lidPoints([[1, 2, 2, 1], [3, 1.5, 1.5], [1, 1, 1, 2]], 1.9, 2.5, 45, box);
    expect([lids.length, lids[0]!.key, new Set(lids.map(lid => Math.round(lid.point.x) + ":" + Math.round(lid.point.y))).size]).toEqual([12, "0:0:3", 12]);
  });
  test("a preview drag between two slot centres touches exactly the wanted slots, as SQLite counts them", () => {
    const ring = Array.from({ length: 6 }, (_, index) => ({ id: "hex-" + index, low: [6 * Math.cos(Math.PI / 3 * index), 6 * Math.sin(Math.PI / 3 * index)], size: [2, 2] }));
    const database = new Database(":memory:");
    database.run("CREATE TABLE slot (id TEXT, x REAL, y REAL, width REAL, height REAL)");
    for (const rect of ring) database.run("INSERT INTO slot VALUES (?, ?, ?, ?, ?)", [rect.id, rect.low[0]!, rect.low[1]!, rect.size[0]!, rect.size[1]!]);
    const span = g.spanningDrag(ring, 3)!;
    const [from, to] = [span.from, span.to].map(id => ring.find(rect => rect.id === id)!.low.map(low => low + 1));
    const touched = database.query("SELECT id FROM slot WHERE x <= max(?1, ?3) AND x + width >= min(?1, ?3) AND y <= max(?2, ?4) AND y + height >= min(?2, ?4) ORDER BY rowid").all(from![0]!, from![1]!, to![0]!, to![1]!) as { id: string }[];
    expect(touched.map(row => row.id)).toEqual([...span.ids]);
    expect([span.ids.length, g.spanningDrag(ring, 7)]).toEqual([3, null]);
  });

  test("2D points agree with three.js orthographic cameras", () => {
    const third = new THREE.OrthographicCamera(-box.width / 2, box.width / 2, -box.height / 2, box.height / 2, -1, 1);
    third.position.set(96, 96, 0);
    third.zoom = 2;
    third.updateProjectionMatrix();
    third.updateMatrixWorld();
    const oracle = new THREE.Vector3(84, 108, 0).project(third);
    const own = g.cellScreen([3, 4], [8, 8], [24, 24], 2, box);
    expect([own.x, own.y].map(Math.round)).toEqual([((oracle.x + 1) / 2) * box.width, ((1 - oracle.y) / 2) * box.height].map(Math.round));
    const rects = [g.parseRect("a", "a (0, 0) 1 × 1")!, g.parseRect("b", "b (3, 0) 1 × 1")!];
    expect([...g.fittedPoints(rects, 640, 1, box).values()]).toEqual([{ x: 80, y: 240 }, { x: 560, y: 240 }]);
    expect([g.parseRect("c", "c"), g.parseRect("c", "(0, 0, 0) 1 × 1"), g.parseRect("c", "(1, 2, 3) 1 × 2 × 3")?.size]).toEqual([null, null, [1, 2, 3]]);
  });
  test("bitmap contradiction pairs are gaps of the example's own patterns, agreeing with SQLite", () => {
    const variant = cases.variants[0];
    const dsl = readdirSync(decodeURIComponent(root) + variant.examples.directory, { recursive: true, encoding: "utf8" }).find(path => path.includes(variant.contradictionExample) && path.endsWith(".dsl.semio"))!;
    const sample = g.bitmapSample(readFileSync(decodeURIComponent(root) + variant.examples.directory + "/" + dsl, "utf8"));
    expect(sample.pixels.length).toBe(sample.width * sample.height);
    const pairs = g.forbiddenPairs(sample);
    const learned = g.patterns(sample);
    database.run("CREATE TABLE cell(pattern INTEGER, at INTEGER, colour INTEGER)");
    const insert = database.query("INSERT INTO cell VALUES (?,?,?)");
    database.transaction(() => learned.forEach((window, pattern) => window.forEach((colour, at) => insert.run(pattern, at, colour))))();
    const held = (at: number, first: number, second: number) => holds("EXISTS(SELECT 1 FROM cell a JOIN cell b ON b.pattern=a.pattern AND b.at=?1 AND b.colour=?3 WHERE a.at=0 AND a.colour=?2)", at, first, second);
    expect(pairs.length).toBeGreaterThan(0);
    expect(pairs.filter(pair => held(pair.dy * sample.patternSize + pair.dx, pair.first, pair.second))).toEqual([]);
    expect(g.forbiddenPairs({ width: 2, height: 2, pixels: [0, 1, 1, 0], patternSize: 2, symmetry: 1, periodic: true })).toContainEqual({ first: 0, second: 0, dx: 1, dy: 0 });
  });
  test("workloads keep the older floor, scale with the step budget and grow per attempt", () => {
    for (const [example, floor] of [[[24, 24], 4096], [[8, 8], 384], [[4, 3, 4], 384], [[8], 256]] as [number[], number][]) {
      const sizes = [0, 1, 2].map(attempt => g.workloadSize(example, 16, attempt, floor).reduce((a, b) => a * b, 1));
      const cells = example.reduce((a, b) => a * b, 1);
      expect(holds("?1>=max(?2, ?3*16) AND ?4>=2*max(?2, ?3*16) AND ?5>?4", sizes[0]!, floor, cells, sizes[1]!, sizes[2]!)).toBe(true);
    }
  });
});

describe("shared chords", () => {
  const editors = Object.fromEntries(cases.variants.map((variant: any) => [variant.variant, g.bindings(sources(variant.editor))])) as Record<string, ReadonlyMap<string, string>>;
  test("all five editors bind the shared scheme, and grids leave Enter and P alone", () => {
    const wrong: string[] = [];
    for (const variant of cases.variants) {
      const { family, mask, depth } = variant.keyboard;
      const bound = editors[variant.variant]!;
      const commands = cases.commands[family];
      const wanted: [string, string][] = (["collapse", "keep", "release"] as const).map(name => [cases.chords[name], commands[name]]);
      wanted.push(...Object.entries(cases.chords[family] as Record<string, string>).map(([name, chord]) => [chord, commands[name]] as [string, string]));
      if (family === "grid") wanted.push([cases.chords.all, commands.all], ...[2, 3, 4, 5, 6, 7, 8, 9].map(key => [String(key), "pin-candidate-" + key] as [string, string]));
      if (mask) wanted.push([cases.chords.mask, commands.mask]);
      if (depth) wanted.push([cases.chords.deeper, commands.deeper], [cases.chords.shallower, commands.shallower]);
      wrong.push(...wanted.filter(([chord, command]) => bound.get(chord) !== command).map(([chord, command]) => variant.variant + " " + chord + " should be " + command + ", is " + bound.get(chord)));
      if (family === "grid") wrong.push(...cases.chords.unboundOnGrids.filter((chord: string) => bound.has(chord)).map((chord: string) => variant.variant + " still binds " + chord));
    }
    expect(wrong).toEqual([]);
  });
  test("the binding reader sees literals and tables and spells chords for the browser", () => {
    const read = g.bindings('const STEP_IDS: [(&str, u32); 2] = [("select-a", 0), ("select-b", 1)]; const STEP_KEYS: [&str; 2] = ["arrowup", "shift+arrowup"]; const CANDIDATE_IDS: [&str; 2] = ["pin-candidate-1", "pin-candidate-2"]; STEP_IDS.iter().zip(STEP_KEYS) CANDIDATE_IDS.iter().zip(1..) .keybinding("delete,shift+u", "release-cells")');
    expect(Object.fromEntries(read)).toEqual({ arrowup: "select-a", "shift+arrowup": "select-b", "1": "pin-candidate-1", "2": "pin-candidate-2", delete: "release-cells", "shift+u": "release-cells" });
    expect(g.bindings("const STEP_KEYS: [&str; 1] = [\"a\"];").size).toBe(0);
    expect(["shift+enter", "mod+a", "shift+alt+arrowdown", "p", "shift+k", "1", "backspace"].map(chord => g.playwrightChord(chord, "Meta"))).toEqual(["Shift+Enter", "Meta+a", "Shift+Alt+ArrowDown", "p", "Shift+K", "1", "Backspace"]);
  });
});

describe("drags and unbound keys", () => {
  test("each drag kind has one outcome", () => {
    const table: [Parameters<typeof w.dragEffect>[0], number, number][] = [["replace", 0, 8], ["replace", 0, 0], ["add", 1, 8], ["add", 1, 1], ["subtract", 8, 0], ["subtract", 8, 8], ["invert", 1, 7], ["invert", 1, 8], ["orbit", 1, 1], ["orbit", 1, 8], ["orbit", 0, 0]];
    expect([w.dragEffect("orbit", 1, 1, 8, false), w.dragEffect("orbit", 1, 1, 8, true)]).toEqual([false, true]);
    expect(table.map(([kind, before, after]) => w.dragEffect(kind, before, after, 8, true))).toEqual([true, false, true, false, true, false, true, false, true, false, false]);
  });
  test("an unbound key that changes anything is rejected", () => {
    const slot = facts();
    expect([w.nothingHappened(slot, slot, 2, 2, null, null), w.nothingHappened(slot, facts({ state: "pinned" }), 2, 2, null, null), w.nothingHappened(slot, slot, 2, 3, null, null), w.nothingHappened(slot, slot, 2, 2, "a", "b"), w.nothingHappened(null, null, 2, 2, null, null)]).toEqual([true, false, false, false, false]);
  });
});

describe("lasso", () => {
  test("the outline starts rightwards and contains what three.js triangles contain", () => {
    const corners = g.boxCorners({ id: "a", low: [0, 0, 0], size: [1, 2, 3] });
    expect([corners.length, new Set(corners.map(String)).size]).toEqual([8, 8]);
    const camera = g.gridCamera([6, 6, 5], 1.9, 2.5);
    const box = { width: 640, height: 480 };
    const points = corners.map(corner => g.project(corner, camera.position, camera.target, 45, box)!);
    const path = g.lassoPath(points, 3);
    expect(path[1]!.x).toBeGreaterThan(path[0]!.x);
    expect(path.at(-1)).toEqual(path[0]!);
    expect(Math.min(...path.map(point => point.x))).toBe(path[0]!.x);
    expect(points.every(point => g.insidePolygon(point, path))).toBe(true);
    const outline = path.slice(0, -1).map(point => new THREE.Vector2(point.x, point.y));
    const triangles = THREE.ShapeUtils.triangulateShape(outline, []).map(face => new THREE.Triangle(...(face.map(index => new THREE.Vector3(outline[index]!.x, outline[index]!.y, 0)) as [THREE.Vector3, THREE.Vector3, THREE.Vector3])));
    for (let x = 1.3; x < box.width; x += 37) for (let y = 0.7; y < box.height; y += 29) expect(g.insidePolygon({ x, y }, path)).toBe(triangles.some(triangle => triangle.containsPoint(new THREE.Vector3(x, y, 0))));
  });
  test("cells are boxed from their sizes and a lasso must take the chosen and leave the rest", () => {
    expect(g.cellBoxes([[1, 2], [3], [4, 5]]).map(item => item.id + " " + item.low + " " + item.size)).toEqual(["0:0:0 0,0,0 1,3,4", "0:0:1 0,0,4 1,3,5", "1:0:0 1,0,0 2,3,4", "1:0:1 1,0,4 2,3,5"]);
    expect([w.lassoTaken(["a", "b"], ["a", "b"], ["c"]), w.lassoTaken(["a"], ["a", "b"], ["c"]), w.lassoTaken(["a", "b", "c"], ["a", "b"], ["c"]), w.lassoTaken(["a", "b"], ["a", "b"], []), w.lassoTaken(null, ["a"], ["c"]), w.lassoTaken(["a"], [], ["c"])]).toEqual([true, false, false, false, false, false]);
  });
});

describe("problem files", () => {
  test("an empty or wrongly named download is rejected", () => {
    expect([w.exportDelivered("wfc3d.glb", 12, "glb"), w.exportDelivered("wfc3d.glb", 0, "glb"), w.exportDelivered("wfc3d.gltf", 12, "glb"), w.exportDelivered("glb", 12, "glb")]).toEqual([true, false, false, false]);
  });
  test("only the same problem that one undo takes back is accepted", () => {
    const row = (id: string, selected = false) => ({ id, label: id, text: id, selected });
    const original = w.problemOf([row("slot:a")], "1 slot");
    const other = w.problemOf([row("slot:b")], "1 slot");
    expect(w.problemOf([row("slot:a", true)], "1 slot")).toBe(original);
    const db = new Database(":memory:");
    db.run("create table seen(step text, problem text)");
    for (const [step, value] of [["original", original], ["other", other], ["imported", original], ["undone", other]]) db.run("insert into seen values (?, ?)", [step!, value!]);
    const pairs = db.query("select group_concat(step) as steps from seen group by problem order by steps").all() as { steps: string }[];
    expect(pairs.map(pair => pair.steps.split(",").sort().join())).toEqual(["imported,original", "other,undone"]);
    expect([w.importedAndUndone(original, other, original, other), w.importedAndUndone(original, other, other, other), w.importedAndUndone(original, other, original, original), w.importedAndUndone(original, original, original, original), w.importedAndUndone("", other, "", other)]).toEqual([true, false, false, false, false]);
  });
  test("a refusal in the wrong language, with another code or with a changed document is rejected", () => {
    const refusal = cases.variants[4].problemFiles.broken;
    const shown = (locale: "en" | "de", code = refusal.code, detail = "unexpected end of input") => ({ code, text: refusal.text[locale] + detail });
    expect(refusal.parserDetail).toBe(true);
    expect([w.fileRefused(shown("de"), refusal, "de", "p", "p"), w.fileRefused(shown("en"), refusal, "de", "p", "p"), w.fileRefused(shown("de", "other.code"), refusal, "de", "p", "p"), w.fileRefused(shown("de"), refusal, "de", "p", "q"), w.fileRefused(null, refusal, "de", "p", "p"), w.fileRefused(shown("de", refusal.code, ""), refusal, "de", "p", "p")]).toEqual([true, false, false, false, false, false]);
  });
  const refusalTable = (source: string) => new Map([...(/const REFUSALS: \[\(&str, &str, &str\); \d+\] = \[\n([\s\S]*?)\n\+?\];/u.exec(source)?.[1] ?? "").matchAll(/\("([^"]+)", "([^"]+)", "([^"]+)"\)/gu)].map(([, code, en, de]) => [code!, { en: en!, de: de! }]));
  const refusalsOf = (variant: any, code: string) => {
    const live = refusalTable(readFileSync(decodeURIComponent(root) + variant.editor.replace(/✏️editor$/u, "🚪️io/🔀️exchange/🦀️.rs"), "utf8"));
    if (live.has(code) || variant.variant !== "bitmap") return live;
    return refusalTable(readFileSync(new URL("./bitmap-import-reasons.patch", import.meta.url), "utf8").split("\n").filter(line => line.startsWith("+")).map(line => line.slice(1)).join("\n"));
  };
  const stated = (variant: any, file: w.FileRefusal & { name: string }) => {
    const row = refusalsOf(variant, file.code).get(file.code);
    if (row === undefined) return null;
    const filled = (text: string) => text.replaceAll("{file}", file.name).split("{detail}")[0]!;
    return { text: { en: filled(row.en), de: filled(row.de) }, parserDetail: row.en.endsWith("{detail}") };
  };
  test("every refusal code of the cases stands in its editor's table, with the table's words", () => {
    for (const variant of cases.variants) for (const file of [variant.problemFiles.refused, variant.problemFiles.broken]) expect({ code: file.code, stated: stated(variant, file) }).toEqual({ code: file.code, stated: { text: file.text, parserDetail: file.parserDetail === true } });
  });
  test("a code no refusal table holds is rejected", () => {
    for (const variant of cases.variants) expect(stated(variant, { ...variant.problemFiles.refused, code: variant.problemFiles.refused.code.replace(".import.", ".media.") })).toBeNull();
  });
  test("every declared format of the cases stands in the editor sources", () => {
    for (const variant of cases.variants) {
      const text = sources(variant.editor.split("/🏅️")[0]);
      for (const format of variant.problemFiles.formats) expect(text).toContain('"' + format + '"');
    }
  });
});
