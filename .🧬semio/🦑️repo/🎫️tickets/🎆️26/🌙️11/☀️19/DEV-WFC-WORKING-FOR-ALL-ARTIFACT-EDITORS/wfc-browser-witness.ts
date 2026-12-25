/** 🧾️ Pure witnesses of the WFC browser acceptance; every verdict is decided here so a broken observation can be rejected without a browser. */

export type Locale = "en" | "de";
export type Text = Readonly<Record<Locale, string>>;
export type Row = Readonly<{ id: string; label: string; text: string; selected: boolean }>;
export type SlotState = "open" | "pinned" | "restricted" | "collapsed" | "decided" | "masked" | "contradiction";
export type Facts = Readonly<{ key: string; state: SlotState; count: number; entropy: number; text: string }>;
export type Sample = Readonly<{ decided: number; total: number; steps: number; picture: string | null }>;
export type Run = Readonly<{ state: string; decided: number; total: number; steps: number }>;
export type Still = Readonly<{ picture: string | null; summary: string; edits: number }>;
export type Form = Readonly<{ action: string; args: Readonly<Record<string, string>> }>;
export type Notice = Readonly<{ code: string; text: string }>;
export type Refusal = Readonly<{ code: string; text: Text }>;

/** 🔑️ A row answers to a key when its DOM id is that key or ends with it after a path or section separator. */
export const rowByKey = (rows: readonly Row[], key: string): Row | null => rows.find(row => row.id === key || row.id.endsWith("/" + key) || row.id.endsWith("." + key)) ?? null;

export const firstInteger = (text: string): number | null => {
  const found = /\d+/u.exec(text);
  return found ? Number(found[0]) : null;
};

export const ratio = (text: string): { decided: number; total: number } | null => {
  const found = /(\d+)\s*\/\s*(\d+)\s*$/u.exec(text.trim());
  return found ? { decided: Number(found[1]), total: Number(found[2]) } : null;
};

/** 🌍️ The text shows the requested language and not the other one. */
export function labelShown(text: string, label: Text, locale: Locale): boolean {
  const other = label[locale === "en" ? "de" : "en"];
  return text.includes(label[locale]) && (label[locale].includes(other) || !text.includes(other));
}

export function headingKey(rows: readonly Row[], pattern: Text, locale: Locale): string | null {
  const matcher = new RegExp(pattern[locale], "u");
  for (const row of rows) {
    const found = matcher.exec(row.label.trim());
    if (found) return found.slice(1).join(":");
  }
  return null;
}

/** 🔬️ Identity, state, domain and entropy of the one inspected slot, or null when any of them is not visibly stated in this language. */
export function slotFacts(rows: readonly Row[], heading: Text, keys: Readonly<{ state: string; count: string; entropy: string }>, states: Readonly<Partial<Record<SlotState, Text>>>, locale: Locale): Facts | null {
  const key = headingKey(rows, heading, locale);
  const [state, count, entropy] = [keys.state, keys.count, keys.entropy].map(name => rowByKey(rows, name));
  if (key === null || !state || !count || !entropy) return null;
  const named = (Object.entries(states) as [SlotState, Text][]).filter(([, label]) => labelShown(state.text, label, locale));
  const domain = firstInteger(count.text.replace(count.label, ""));
  const bits = /(\d+\.\d{3})/u.exec(entropy.text);
  return named.length === 1 && domain !== null && bits ? { key, state: named[0]![0], count: domain, entropy: Number(bits[1]), text: state.text } : null;
}

export const openSlot = (facts: Facts | null): boolean => facts !== null && facts.state === "open" && facts.count > 1 && facts.entropy > 0;

/** ✋️ Partial collapse removes exactly one candidate, full collapse leaves one and release restores the domain, each on the same slot. */
export function handEffect(kind: "restrict" | "pin" | "release", before: Facts | null, after: Facts | null, pinnedBefore: number | null, pinnedAfter: number | null): boolean {
  if (!before || !after || pinnedBefore === null || pinnedAfter === null || before.key !== after.key) return false;
  if (kind === "restrict") return (after.state === "restricted" || (after.state === "collapsed" && after.count === 1)) && after.count === before.count - 1 && pinnedAfter === pinnedBefore;
  if (kind === "pin") return after.state === "pinned" && after.count === 1 && after.entropy === 0 && pinnedAfter === pinnedBefore + 1;
  return openSlot(after) && after.count >= before.count && pinnedAfter === pinnedBefore - (before.state === "pinned" ? 1 : 0);
}

export const collapsedByHand = (facts: Facts | null): boolean => facts !== null && facts.count === 1 && facts.entropy === 0 && (facts.state === "collapsed" || facts.state === "pinned" || facts.state === "decided");

/** 🧱️ A scoped collapse leaves an unselected slot in its state and pins nothing beyond the selection. */
export function outsideUnchanged(before: Facts | null, after: Facts | null, pinnedBefore: number | null, pinnedAfter: number | null, selected: number): boolean {
  if (!before || !after || pinnedBefore === null || pinnedAfter === null) return false;
  return before.key === after.key && before.state === after.state && after.count <= before.count && pinnedAfter >= pinnedBefore && pinnedAfter - pinnedBefore <= selected;
}

export function selectionShown(before: readonly string[] | string | null, after: readonly string[] | string | null, id: string): boolean {
  if (before === null || after === null) return false;
  if (typeof before === "string" || typeof after === "string") return typeof before === "string" && typeof after === "string" && before !== after;
  return !before.includes(id) && after.includes(id);
}

/** 🎞️ Open slots fall across the steps and every step that decides something visibly repaints the preview. */
export function liveSteps(samples: readonly Sample[]): boolean {
  if (samples.length < 3 || samples.some(sample => sample.picture === null || sample.total !== samples[0]!.total)) return false;
  const pairs = samples.slice(1).map((sample, index) => [samples[index]!, sample] as const);
  return samples.at(-1)!.decided > samples[0]!.decided && pairs.every(([left, right]) => right.steps > left.steps && (left.decided === right.decided || left.picture !== right.picture));
}

export const heldPause = (first: Run | null, second: Run | null): boolean => first !== null && second !== null && first.state === "paused" && second.state === "paused" && first.steps === second.steps && first.decided === second.decided && first.decided < first.total;

export const singleStep = (before: Run | null, after: Run | null): boolean => before !== null && after !== null && before.state === "paused" && after.state === "paused" && after.steps === before.steps + 1;

export const resumed = (held: Run | null, later: Run | null): boolean => held !== null && later !== null && held.state === "paused" && later.state !== "paused" && later.state !== "aborted" && later.steps > held.steps;

export const unchanged = (before: Still, after: Still): boolean => before.picture !== null && before.picture === after.picture && before.summary !== "" && before.summary === after.summary && before.edits === after.edits;

export const cancelledCleanly = (run: Run | null, before: Still, after: Still): boolean => run?.state === "aborted" && unchanged(before, after);

/** 📣️ The notice of a refusal carries its code and the words of the requested language, `{n}` filled with the number of affected slots. */
export const refusalShown = (notice: Notice | null, refusal: Refusal, locale: Locale, affected = 1): boolean => notice !== null && notice.code === refusal.code && labelShown(notice.text, { en: refusal.text.en.replace("{n}", String(affected)), de: refusal.text.de.replace("{n}", String(affected)) }, locale);

/** 🙅️ Collapsing nothing names the missing selection, starts no run and changes nothing. */
export const refusedEmpty = (notice: Notice | null, refusal: Refusal, locale: Locale, runBefore: string | null, runAfter: string | null, before: Still, after: Still): boolean => refusalShown(notice, refusal, locale) && runBefore === runAfter && unchanged(before, after);

/** 🚧️ A tile the kept restriction excludes is not offered, or pressing it is told and leaves the pinned slot as it was. */
export function excludedPinRefused(held: Facts | null, after: Facts | null, pinnedBefore: number | null, pinnedAfter: number | null, offered: boolean, notice: Notice | null, refusal: Refusal, locale: Locale): boolean {
  if (held?.state !== "pinned" || !after || pinnedBefore === null || pinnedAfter !== pinnedBefore) return false;
  return after.key === held.key && after.state === held.state && after.text === held.text && (!offered || refusalShown(notice, refusal, locale));
}

/** 🧱️ With several slots selected one excluded target refuses the whole edit: every slot and the pin count stay, and the notice says how many are affected. */
export function excludedBatchRefused(before: readonly (Facts | null)[], after: readonly (Facts | null)[], pinnedBefore: number | null, pinnedAfter: number | null, offered: boolean, notice: Notice | null, refusal: Refusal, locale: Locale, affected: number): boolean {
  if (before.length < 2 || after.length !== before.length || pinnedBefore === null || pinnedAfter !== pinnedBefore) return false;
  if (!before.every((facts, index) => facts !== null && after[index]?.key === facts.key && after[index]!.state === facts.state && after[index]!.count === facts.count)) return false;
  return !offered || (refusalShown(notice, refusal, locale, affected) && [...notice!.text.matchAll(/\d+/gu)].some(found => found[0] === String(affected)));
}

/** 🧯️ A run stopped at its backtrack limit keeps the slots it had decided, decides not all, and names the limit in this language. */
export const keptAtBacktrackLimit = (run: Run | null, kept: readonly (Facts | null)[], total: number, panel: string, words: Text, locale: Locale): boolean =>
  run !== null && run.state !== "aborted" && run.total === total && run.decided >= kept.length && run.decided < total && kept.length > 0 && kept.every(collapsedByHand) && labelShown(panel, words, locale);

/** 🌳️ The artifact panel marks the row of one slot as selected. */
export const treeSynced = (rows: readonly Row[], id: string): boolean => rowByKey(rows.filter(row => row.selected), id) !== null;

export const runState = (status: string, labels: Readonly<Record<string, Text>>): string => Object.entries(labels).find(([, label]) => status.startsWith(label.en) || status.startsWith(label.de))?.[0] ?? "other";

export const keptPreview = (pinnedBefore: number | null, pinnedAfter: number | null, decided: number | null): boolean => pinnedBefore !== null && pinnedAfter !== null && decided !== null && pinnedAfter > pinnedBefore && pinnedAfter === decided;

/** 🏗️ The run reports exactly as many slots as the authored workload has. */
export const workloadShown = (total: number, size: readonly number[]): boolean => size.length > 0 && total === size.reduce((product, axis) => product * axis, 1);

export const contradictionShown = (facts: Facts | null): boolean => facts !== null && facts.state === "contradiction";

export const contradictionRecovered = (broken: Facts | null, healed: Facts | null): boolean => contradictionShown(broken) && healed !== null && healed.key === broken!.key && healed.state !== "contradiction" && healed.count > 0;

export function undoRedo(before: string | null, edited: string | null, undone: string | null, redone: string | null): boolean {
  return !!before && !!edited && edited !== before && undone === before && redone === edited;
}

/** 🔢️ A selection of several slots names exactly the expected number. */
export const selectedCount = (heading: string | null, expected: number): boolean => heading !== null && expected > 1 && Number(heading) === expected;

/** 🌐️ Select all reaches every slot, or every slot that is not masked. */
export const selectedAll = (heading: string | null, total: number, masked: number): boolean => selectedCount(heading, total) || selectedCount(heading, total - masked);

/** 🏔️ Select all on a large document counts every unmasked slot, or is refused above the editor's batch limit. */
export const largeSelection = (counted: string | null, total: number, masked: number, limit: Readonly<{ cells: number; code: string }> | null, notice: Notice | null): boolean => limit && total - masked > limit.cells ? notice?.code === limit.code : selectedAll(counted, total, masked);

/** ➕️ A view holds both slots of an added selection: both ids, or pixels that differ from the single selection. */
export function additionShown(single: readonly string[] | string | null, both: readonly string[] | string | null, ids: readonly string[]): boolean {
  if (single === null || both === null) return false;
  if (typeof single === "string" || typeof both === "string") return typeof single === "string" && typeof both === "string" && single !== both;
  return ids.length > 1 && ids.every(id => both.includes(id));
}

/** 🎯️ A scoped collapse decides every selected slot in the preview only: it pins nothing and leaves every probed outside slot as it was. */
export function onlySelectedChanged(selected: readonly (Facts | null)[], outside: readonly (readonly [Facts | null, Facts | null])[], pinnedBefore: number | null, pinnedAfter: number | null, newPins: readonly string[] | null): boolean {
  if (pinnedBefore === null || pinnedAfter === null || selected.length < 2 || outside.length === 0 || !selected.every(collapsedByHand)) return false;
  const keys = new Set(selected.map(facts => facts!.key));
  const delta = pinnedAfter - pinnedBefore;
  if (delta !== 0 || (newPins !== null && newPins.length !== 0)) return false;
  return outside.every(([before, after]) => outsideUnchanged(before, after, pinnedBefore, pinnedAfter, keys.size));
}

/** 🗣️ German rows that call a hand pin anything but "Angeheftet"; "Festgelegt" stays reserved for what the solver decided. */
export const wordingViolations = (rows: readonly Row[], states: Readonly<Partial<Record<SlotState, Text>>>): string[] =>
  rows.filter(row => /ausschliess/iu.test(row.text) || /festleg|festgeleg|festgesetzt|fixier/iu.test(row.text) && !/\.(decided|result)$/u.test(row.id)
    && !(row.id.endsWith(".state") && (["collapsed", "decided"] as const).some(state => states[state] !== undefined && row.text.includes(states[state]!.de)))).map(row => row.text);

export const pinWording = (rows: readonly Row[], pinIds: RegExp, label: Text, locale: Locale): boolean => {
  const pins = rows.filter(row => pinIds.test(row.id));
  return pins.length > 0 && pins.every(row => row.text.toLowerCase().includes(label[locale].toLowerCase()));
};

export type GraphSample = Readonly<{ decided: number; status: Readonly<Record<string, { status: string; message?: string }>> | null; nodes: string; line: string }>;

/** 📶️ A running graph window badges real slots and repaints its nodes whenever the run decided something. */
export function graphRunShown(samples: readonly GraphSample[], slots: readonly string[]): boolean {
  if (samples.length < 3 || samples.some(sample => sample.nodes === "")) return false;
  const badges = samples.flatMap(sample => Object.entries(sample.status ?? {}));
  return badges.some(([, badge]) => badge.status === "computing" || badge.status === "queued")
    && badges.every(([id]) => slots.includes(id.replace(/^slot:/u, "")))
    && samples.slice(1).every((sample, index) => sample.decided === samples[index]!.decided || sample.nodes !== samples[index]!.nodes)
    && samples.at(-1)!.nodes !== samples[0]!.nodes;
}

export const graphRunCleared = (status: Readonly<Record<string, { status: string }>> | null): boolean => Object.values(status ?? {}).every(badge => badge.status !== "computing" && badge.status !== "queued");

export type RunLine = Readonly<{ phase: string; collapsed: number; pinned: number; total: number; last: string | null }>;
export type LineWords = Readonly<{ phases: Readonly<Record<string, Text>>; collapsed: Text; pinned: Text; slots: Text; last: Text }>;

/** 📰️ The line above a graph canvas: phase, collapsed, pinned and all slots, and the slot decided last, in one language. */
export function runLine(text: string, words: LineWords, locale: Locale): RunLine | null {
  const count = (label: Text) => " · " + label[locale] + ": (\\d+)";
  const found = new RegExp("^(.+?)" + count(words.collapsed) + count(words.pinned) + count(words.slots) + "(?: · " + words.last[locale] + ": (\\S+))?$", "u").exec(text.trim());
  const phase = found && Object.entries(words.phases).find(([, label]) => label[locale] === found[1])?.[0];
  return found && phase ? { phase, collapsed: Number(found[2]), pinned: Number(found[3]), total: Number(found[4]), last: found[5] ?? null } : null;
}

/** ⏸️ While stepping, the line says paused, counts every slot, never counts down, advances and names a real slot. */
export function runLinesFollow(lines: readonly (RunLine | null)[], slots: readonly string[]): boolean {
  if (lines.length < 3 || lines.some(line => line === null || line.phase !== "paused" || line.total !== slots.length || line.collapsed + line.pinned > line.total || (line.last !== null && !slots.includes(line.last)))) return false;
  const decided = lines.map(line => line!.collapsed + line!.pinned);
  return decided.slice(1).every((value, index) => value >= decided[index]!) && decided.at(-1)! > decided[0]! && lines.some(line => line!.last !== null);
}

/** 🔤️ Every slot node of a running graph states pinned, collapsed or its candidate count in words, and one says it was just decided. */
export function nodesStated(nodes: string, slots: readonly string[], states: readonly Text[], decided: Text, locale: Locale): boolean {
  const texts = JSON.parse(nodes || "{}") as Record<string, string>;
  return slots.length > 0 && slots.every(slot => states.some(word => texts[slot]?.includes(word[locale]))) && slots.some(slot => texts[slot]?.includes(decided[locale]));
}

/** 💥️ A contradiction badges its slot with a reason, names it on the node and turns the line's phase. */
export function graphContradiction(sample: GraphSample, line: RunLine | null, word: Text, locale: Locale): boolean {
  const texts = JSON.parse(sample.nodes || "{}") as Record<string, string>;
  return line?.phase === "contradiction" && Object.entries(sample.status ?? {}).some(([slot, badge]) => badge.status === "error" && !!badge.message && !!texts[slot]?.includes(word[locale]));
}

/** 🧮️ The line's two counts are those of the nodes marked as collapsed by the solver and as pinned by hand. */
export function countsSolverOnly(line: RunLine | null, nodes: string, collapsed: Text, pinned: Text, locale: Locale): boolean {
  const texts = Object.values(JSON.parse(nodes || "{}") as Record<string, string>);
  const marked = (word: Text) => texts.filter(text => text.includes(word[locale] + ":")).length;
  return line !== null && texts.length === line.total && line.collapsed === marked(collapsed) && line.pinned === marked(pinned);
}

/** 🔲️ What a whole-surface drag did to the selection: replace, add, subtract and invert draw a rectangle, orbit leaves it alone. */
export function dragEffect(kind: "replace" | "add" | "subtract" | "invert" | "orbit", before: number, after: number, total: number, moved = false): boolean {
  if (total < 3) return false;
  if (kind === "replace") return before === 0 && after === total;
  if (kind === "add") return before > 0 && before < total && after === total;
  if (kind === "subtract") return before === total && after === 0;
  if (kind === "invert") return before > 0 && after === total - before;
  return before > 0 && after === before && moved;
}

/** 🪢️ A closed path takes every chosen slot and none whose centre lies outside it. */
export function lassoTaken(selected: readonly string[] | null, chosen: readonly string[], outside: readonly string[]): boolean {
  return selected !== null && chosen.length > 0 && outside.length > 0 && chosen.every(id => selected.includes(id)) && outside.every(id => !selected.includes(id));
}

/** 🤫️ An unbound key changes neither the slot, the pins nor the run. */
export const nothingHappened = (before: Facts | null, after: Facts | null, pinnedBefore: number | null, pinnedAfter: number | null, runBefore: string | null, runAfter: string | null): boolean =>
  before !== null && after !== null && pinnedBefore !== null && before.key === after.key && before.state === after.state && before.count === after.count && pinnedBefore === pinnedAfter && runBefore === runAfter;

export const tileRow = (rows: readonly Row[], tile: string, label: string): Row | null => rows.find(row => new RegExp("(^|[./:])" + tile + "$", "u").test(row.id) && row.text.includes(label)) ?? null;

export const tileRestored = (before: Row | null, after: Row | null): boolean => before !== null && after !== null && before.text === after.text;

export const historyRestored = (before: readonly string[], after: readonly string[]): boolean => before.length > 0 && before.every((entry, index) => after[index] === entry);

export const reloadedSame = (before: readonly (string | null)[], after: readonly (string | null)[]): boolean => before.length > 0 && before.length === after.length && before.every((value, index) => value !== null && after[index] === value);

/** 🧹️ Dismissing a finished run removes it and keeps the solved picture. */
export const dismissedKeepsPreview = (removed: boolean, solved: string | null, shown: string | null): boolean => removed && solved !== null && shown === solved;

/** 🌱️ A document change hides the prior solution and a refill draws a new one. */
export const refilled = (solved: string | null, edited: string | null, again: string | null): boolean => solved !== null && edited !== null && again !== null && edited !== solved && again !== edited;

export type Sight = Readonly<{ key: string | null; text: string; state: SlotState | null; count: number | null; board: string | null }>;
export type Traffic = Readonly<{ at: number; out: boolean; bytes: number }>;
export type Mirror = Readonly<Partial<Record<SlotState, Text>>>;

/** 🛰️ The section of the kept selection changes at least twice, counted from the text before the start. */
export const inspectorFollowed = (before: string, samples: readonly Sight[], key: string): boolean =>
  before !== "" && samples.every(sample => sample.key === key && sample.text !== "") && samples.filter((sample, index) => sample.text !== (index ? samples[index - 1]!.text : before)).length >= 2;

/** 🪞️ The graph or board text of one slot states the inspected state and candidate count; a caption cut before its body states nothing wrong. */
export function mirrored(sight: Sight, mirror: Mirror, locale: Locale): boolean {
  const words = sight.state === null ? undefined : mirror[sight.state]?.[locale];
  if (sight.board === null || words === undefined || sight.count === null) return false;
  const at = sight.board.indexOf(words.replace("{n}", String(sight.count)));
  return (at >= 0 && (!words.startsWith("{n}") || !/\d/u.test(sight.board[at - 1] ?? ""))) || sight.board.endsWith("…");
}

/** 🖼️ A canvas has no text per cell: whenever the inspected state or count of the same selection changes, the board has repainted. */
export const boardRepainted = (samples: readonly Sight[]): boolean => samples.length > 1 && samples.every(sample => sample.board !== null)
  && samples.slice(1).every((sample, index) => sample.key !== samples[index]!.key || (sample.state === samples[index]!.state && sample.count === samples[index]!.count) || sample.board !== samples[index]!.board);

/** 🕰️ A finished run's section stays as it was until it is kept or discarded. */
export const sectionStays = (before: string, finished: string, later: string): boolean => finished !== "" && finished !== before && later === finished;

/** 🧹️ A cancelled or discarded run leaves the section as it was before the start. */
export const sectionGone = (before: string, during: string, after: string): boolean => before !== "" && during !== before && after === before;

const TAKEN_BACK = /contradicted, taken back|widerspruch, zurückgenommen/iu;
const AGAIN = /(\d+) (?:possible again|wieder möglich)|wieder (\d+) möglich/iu;
const NOTHING_FITS = /no (?:tile|colour|candidate)s? (?:fits|left)|keine (?:kachel|farbe) passt|kein kandidat übrig/iu;
const again = (line: string): number | null => { const found = AGAIN.exec(line); return found ? Number(found[1] ?? found[2]) : null; };

/** ⚖️ A take-back names a number above zero, "no … fits" goes with a count of zero only, and inspector and board name the same number. */
export function countWordsAgree(inspector: readonly string[], board: readonly string[], count: number | null): boolean {
  const lines = [...inspector, ...board];
  const named = lines.map(again).filter(value => value !== null);
  if (lines.some(line => TAKEN_BACK.test(line) && !(Number(again(line)) > 0)) || named.some(value => !(value! > 0))) return false;
  if (lines.some(line => NOTHING_FITS.test(line)) && (named.length > 0 || (count !== null && count !== 0))) return false;
  return new Set(named).size <= 1;
}

export const legendShown = (rows: readonly Row[], title: Text, locale: Locale): boolean => rows.some(row => row.label === title[locale]) && rows.filter(row => /legend\./u.test(row.id)).length >= 5;

/** 🪧️ Every selected slot's name appears in the window's own text. */
export const namesShown = (texts: readonly string[], ids: readonly string[]): boolean => ids.length > 0 && ids.every(id => texts.some(text => text.includes(id)));

/** 🚫️ An excluded candidate says it is unavailable and offers no pin button. */
export const unavailableShown = (rows: readonly Row[], words: Text, offered: boolean, locale: Locale): boolean => !offered && rows.some(row => row.text.includes(words[locale]));

/** ⏱️ One step split at the last answer of the guest: worker turnaround, then the page until the painted frame. */
export function stepCost(traffic: readonly Traffic[], clicked: number, painted: number): { bytesOut: number; bytesIn: number; guestMs: number; pageMs: number } | null {
  const during = traffic.filter(row => row.at >= clicked && row.at <= painted);
  const sent = during.filter(row => row.out), received = during.filter(row => !row.out);
  if (!sent.length || !received.length) return null;
  const answered = Math.max(...received.map(row => row.at));
  const total = (rows: readonly Traffic[]) => rows.reduce((sum, row) => sum + row.bytes, 0);
  return { bytesOut: total(sent), bytesIn: total(received), guestMs: answered - Math.min(...sent.map(row => row.at)), pageMs: painted - answered };
}

export const cancelPrompt = (ms: number | null, limit: number): boolean => ms !== null && ms >= 0 && ms <= limit;

/** 📤️ A download of the asked format that holds something. */
export const exportDelivered = (fileName: string, bytes: number, format: string): boolean => fileName.toLowerCase().endsWith("." + format) && bytes > 0;

/** 🗂️ What a document shows of its problem: every panel row without its selection mark, then the document summary. */
export const problemOf = (rows: readonly Row[], summary: string): string => rows.length === 0 && summary === "" ? "" : JSON.stringify([rows.map(row => [row.id, row.label, row.text]), summary]);

/** 📥️ The exported file brings the same problem back over another one, and one undo returns that other one. */
export const importedAndUndone = (original: string, other: string, imported: string, undone: string): boolean => original !== "" && other !== "" && original !== other && imported === original && undone === other;

/** 🧩️ A refused file's notice; with `parserDetail` the text is the stable part and the parser's own finding, in its own words, follows it. */
export type FileRefusal = Refusal & Readonly<{ parserDetail?: boolean }>;

/** 🚫️ A file the editor refuses names why in the person's language and leaves the document as it was. */
export const fileRefused = (notice: Notice | null, refusal: FileRefusal, locale: Locale, before: string, after: string): boolean => refusalShown(notice, refusal, locale) && (!refusal.parserDetail || notice!.text.split(refusal.text[locale])[1]!.trim() !== "") && before !== "" && before === after;
