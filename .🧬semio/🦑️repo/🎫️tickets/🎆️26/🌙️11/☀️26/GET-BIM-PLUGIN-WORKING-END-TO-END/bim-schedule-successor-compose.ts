import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { link, lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import Ajv from "ajv";
import { diffArrays } from "diff";

type Row = { stage: "guest" | "host"; path: string; before: string | null; after: string; source?: "live" | "object" };
type Review = { schema: "semio.bim.source-layer-review/v1"; changes: Row[] };
type Edit = { start: number; end: number; lines: string[] };

const folder = import.meta.dirname;
const generated = join(folder, "🗑️generated");
const objects = join(generated, "sheet-objects");
const draftObjects = join(generated, "schedule-final-draft-objects");
const parentPin = "5a6ca2777def51351f383296cdfb613d4e170d5a6d3969baac9f5021219087ee";
const schedulePin = "b16e2f0c49fcd09285290fe3bb9b7fc4d5c01f96c71de0d82141b13c23dbca3c";
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const schemaPin = "f213544f6eadbd4510e0708e50e6620a5b702cedf13118c5a8dc3e5481d9a536";
const previous = [
  [generated, "bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json", "8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],
  [generated, "bim-dxf-mounted-cancel-merged.json", "5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
  [folder, "bim-dxf-history-limit-layer-review.json", "4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
  [folder, "bim-ifc-header-preview-shared-layer-review.json", "05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
] as const;
const toolingPin = "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b";
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const lines = (source: string) => source.match(/[^\n]*\n|[^\n]+$/gu) ?? [];

function sourceEdits(base: string[], next: string[]): Edit[] {
  const edits: Edit[] = [];
  let at = 0;
  let edit: Edit | undefined;
  for (const part of diffArrays(base, next)) {
    if (!part.added && !part.removed) {
      if (edit) edits.push(edit);
      edit = undefined;
      at += part.value.length;
      continue;
    }
    edit ??= { start: at, end: at, lines: [] };
    if (part.removed) {
      at += part.value.length;
      edit.end = at;
    } else {
      edit.lines.push(...part.value);
    }
  }
  if (edit) edits.push(edit);
  return edits;
}

function touches(left: Edit, right: Edit): boolean {
  if (left.start === left.end) return left.start >= right.start && left.start <= right.end;
  if (right.start === right.end) return right.start >= left.start && right.start <= left.end;
  return left.start < right.end && right.start < left.end;
}

/** 🪡 Replays two disjoint edits at their original line ranges. */
export function mergeScheduleSourceV1(original: string, selected: string, schedule: string): string {
  const base = lines(original);
  const a = sourceEdits(base, lines(selected));
  const b = sourceEdits(base, lines(schedule));
  for (const left of a) for (const right of b) assert.ok(!touches(left, right), "Overlapping source edits");
  const merged: string[] = [];
  let at = 0;
  for (const edit of [...a, ...b].sort((x, y) => x.start - y.start)) {
    merged.push(...base.slice(at, edit.start), ...edit.lines);
    at = edit.end;
  }
  return merged.concat(base.slice(at)).join("");
}

async function pinned(path: string, pin: string) {
  assert.ok((await lstat(path)).isFile(), "Expected an exact physical input " + path);
  const bytes = await readFile(path);
  assert.equal(sha(bytes), pin, path);
  return bytes;
}

async function fileIdentity(path: string) {
  try {
    assert.ok((await lstat(path)).isFile(), "Expected a physical source path " + path);
    return sha(await readFile(path));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw error;
  }
}

function reviewPath(path: string) {
  assert.ok(!isAbsolute(path) && !/[\\:\u0000-\u001f]/u.test(path) && path.split("/").every(part => part && part !== "." && part !== ".."), path);
  return path;
}

/** 🧾 Prepares an unselected review over the exact repaired preview ancestry. */
export async function prepareBimScheduleSuccessorV1() {
  const schema = JSON.parse((await pinned(join(folder, "bim-source-layer-review.schema.json"), schemaPin)).toString());
  const validate = new Ajv().compile<Review>(schema);
  const readReview = async (directory: string, name: string, pin: string) => {
    const value: unknown = JSON.parse((await pinned(join(directory, name), pin)).toString());
    assert.ok(validate(value), JSON.stringify(validate.errors));
    assert.equal(new Set(value.changes.map(row => reviewPath(row.path))).size, value.changes.length);
    return value;
  };
  const [parent, draft, sourceBytes, ancestors, tooling] = await Promise.all([
    readReview(generated, "bim-route-lturn-5a6ca2777def51351f38.json", parentPin),
    readReview(generated, "bim-schedule-final-draft-review.json", schedulePin),
    pinned(join(generated, "bim-candidate-source-1625.json"), sourcePin),
    Promise.all(previous.map(([directory, name, pin]) => readReview(directory, name, pin))),
    readReview(folder, "bim-tooling-projection-layer-review.json", toolingPin),
  ]);
  const root = JSON.parse(sourceBytes.toString()).root;
  assert.ok(typeof root === "string" && isAbsolute(root), "Invalid frozen source root");
  assert.equal(parent.changes.length, 123);
  assert.equal(draft.changes.length, 35);
  const disallowed = new Set(tooling.changes.map(row => row.path));
  const ancestry = new Map<string, Row[]>();
  for (const review of ancestors) {
    for (const row of review.changes) {
      const chain = ancestry.get(row.path) ?? [];
      chain.push(row);
      ancestry.set(row.path, chain);
    }
  }
  const combined = new Map<string, Row>();
  const writes = new Map<string, Buffer>();
  const rebased: string[] = [];
  for (const row of parent.changes) {
    assert.equal(row.source, "object");
    assert.ok(!disallowed.has(row.path), "Tooling overlaps the selected parent");
    await pinned(join(objects, row.after), row.after);
    combined.set(row.path, row);
  }
  for (const row of draft.changes) {
    assert.equal(row.source, "object");
    assert.ok(!disallowed.has(row.path), "Tooling overlaps the Schedule draft");
    const path = join(root, row.path);
    assert.ok(Buffer.byteLength(path) <= 256, "Schedule source path exceeds 256 bytes " + row.path);
    const parentRow = combined.get(row.path);
    let effective = await fileIdentity(path);
    for (const prior of ancestry.get(row.path) ?? []) {
      assert.equal(effective, prior.before, "Intervening source differs " + row.path);
      await pinned(join(objects, prior.after), prior.after);
      effective = prior.after;
    }
    if (parentRow) {
      assert.equal(parentRow.stage, row.stage, row.path);
      assert.equal(effective, parentRow.before, "Parent preimage differs " + row.path);
    }
    let bytes = await pinned(join(draftObjects, row.after), row.after);
    const expected = parentRow ? parentRow.after : effective;
    if (row.before !== expected) {
      assert.ok(parentRow && row.before, "Schedule preimage differs " + row.path);
      const old = await pinned(join(objects, row.before), row.before);
      const current = await pinned(join(objects, parentRow.after), parentRow.after);
      bytes = Buffer.from(mergeScheduleSourceV1(old.toString(), current.toString(), bytes.toString()));
      if (row.path.includes("🖇️underlays/🪟️windows/")) {
        assert.equal(sha(bytes), "db0bd387f5c2ba6799df837f2b44e6e6abf9f2377ddaa9e956680d7b27cfb7eb");
      }
      rebased.push(row.path);
    }
    const after = sha(bytes);
    assert.notEqual(after, effective, "Schedule review would produce an unchanged row " + row.path);
    writes.set(after, bytes);
    combined.set(row.path, { ...row, before: effective, after });
  }
  assert.equal(rebased.length, 3);
  const review = { schema: parent.schema, changes: [...combined.values()] };
  assert.ok(validate(review), JSON.stringify(validate.errors));
  assert.equal(review.changes.length, 144);
  return { review, writes, rebased, parentPin, schedulePin };
}

async function publish(path: string, bytes: Buffer) {
  const temporary = await mkdtemp(join(dirname(path), "sc-"));
  try {
    const data = join(temporary, "x");
    await writeFile(data, bytes, { flag: "wx" });
    try {
      await link(data, path);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      await pinned(path, sha(bytes));
    }
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

if (import.meta.main) {
  const { review, writes, rebased, parentPin, schedulePin } = await prepareBimScheduleSuccessorV1();
  for (const [hash, bytes] of writes) await publish(join(objects, hash), bytes);
  const bytes = Buffer.from(JSON.stringify(review) + "\n");
  const pin = sha(bytes);
  const path = join(generated, "bim-schedule-successor-" + pin.slice(0, 20) + ".json");
  await publish(path, bytes);
  console.log(JSON.stringify({ path, pin, parentPin, schedulePin, paths: review.changes.length, rebased, selected: false }));
}
