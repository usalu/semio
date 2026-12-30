import { readFileSync } from "node:fs";
import { join } from "node:path";
import { blocks, clearNote, insert, journey, newDocument, openFile, palette, persisted, plain, ready, scene, source, spot, stored, until, workspace } from "./🐍️journey-lib.mjs";

const root = join(workspace, "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
const fixture = JSON.parse(readFileSync(join(root, "📥️json-delivery/🔣️.json"), "utf8"));
const document = JSON.parse(readFileSync(join(root, "🔬️contract/🪪️document/🔣️.json"), "utf8")).document;

export const noteJsonDelivery = Object.fromEntries(fixture.cases.map(test => [`note-json-${test.id}`, {
  optIn: true,
  async run(page, { check, expect }) {
    await clearNote(page);
    if (test.outcome !== "opened") await insert(page, "note.checklist", await spot(page, 0.3, 0.3));
    const before = await blocks(page);
    const checkpoint = await stored(page);
    const text = test.source === "contract.document" ? JSON.stringify(document) : test.text;
    await openFile(page, { name: test.name, mimeType: "application/json", buffer: Buffer.from(text) });
    if (test.outcome === "opened") {
      const after = await until(page, (rows) => rows.length === document.blocks.length, 10000);
      check("declared Note JSON opens the fixture", after.length === document.blocks.length && after.every((row, i) => row.kind === document.blocks[i].kind), after.map((row) => row.kind));
      if (after.length === document.blocks.length) {
        const saved = await persisted(page, checkpoint.digest);
        check("the imported document reaches device storage", Boolean(saved.digest && saved.digest !== checkpoint.digest));
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page);
        const reloaded = await until(page, (rows) => rows.length === document.blocks.length, 10000);
        check("the complete imported document survives reload", after.every((row) => reloaded.some((item) => item.id === row.id)), reloaded.map((row) => row.id));
      }
    } else {
      expect(/notice/u);
      const refusal = test.outcome === "not-note" ? /no editor|unsupported|unknown/iu : /invalid|corrupt|unreadable|not a note/iu;
      const notice = await page.locator("[data-semio-transient-notice]").filter({ hasText: refusal }).first().innerText({ timeout: 10000 }).catch(() => "");
      check("the file refusal is visible and specific", refusal.test(notice), notice);
      const after = await blocks(page);
      check("refusal preserves the original document", after.length === before.length && before.every((row) => after.some((item) => item.id === row.id)), { before: before.map((row) => row.id), after: after.map((row) => row.id) });
    }
  },
}]));

noteJsonDelivery["note-json-owner"] = { optIn: true, async run(page, { check, expect }) {
  const source = (await scene(page)).document.id;
  const waiting = page.waitForEvent("filechooser");
  await page.locator('[id="framework.document.open"]').click();
  const chooser = await waiting;
  await newDocument(page);
  let replacement;
  for (let i = 0; i < 120; i++) {
    replacement = (await scene(page))?.document?.id;
    if (replacement && replacement !== source) break;
    await page.waitForTimeout(250);
  }
  check("another document is active before the chooser returns", Boolean(replacement && replacement !== source), { source, replacement });
  expect(/notice/u);
  await chooser.setFiles({ name: "delayed.note.json", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(document)) });
  await page.waitForTimeout(10000);
  const after = await scene(page);
  check("the old chooser cannot replace the new document", after?.document?.id === replacement && (await blocks(page)).length === 0, { replacement, actual: after?.document?.id });
} };

/** 📚️ A natural file beyond the contiguous transport byte ceiling. */
export function pagedNoteFixture() {
  const recipe = JSON.parse(readFileSync(new URL("./🧫️paged-note-json.json", import.meta.url), "utf8"));
  const textBlock = document.blocks.find(block => block.kind === "text");
  const content = index => `${index} ${recipe.repeatText.repeat(recipe.repeatsPerBlock).trimEnd()}`;
  const expected = Array.from({ length: recipe.blockCount }, (_, index) => {
    const id = recipe.idPrefix + index;
    return {
      ...textBlock,
      id,
      name: id,
      x: (index % recipe.columns) * recipe.columnSpacing,
      y: Math.floor(index / recipe.columns) * recipe.rowSpacing,
      width: 360,
      height: 190,
      content: {
        handle: { childId: id + "-child", target: { artifactId: id + "-text", dialect: textBlock.content.handle.target.dialect } },
        paragraphs: [{ runs: [{ text: content(index) }] }],
      },
    };
  });
  const { linkedArtifact, ...baseDocument } = document;
  const buffer = Buffer.from(JSON.stringify({ ...baseDocument, title: recipe.documentTitle, assets: {}, blocks: expected }));
  return { recipe, content, expected, buffer };
}

/** 📚️ Exercises the paged path with ordinary UTF-8 Note text and the real file picker. */
noteJsonDelivery["note-json-paged"] = { optIn: true, async run(page, { check }) {
  const { recipe, content, expected, buffer } = pagedNoteFixture();
  const expectedIds = new Set(expected.map(row => row.id));
  const matches = rows => rows.length === expected.length &&
    new Set(rows.map(row => row.id)).size === expectedIds.size &&
    rows.every(row => row.kind === "text" && expectedIds.has(row.id)) &&
    recipe.contentCheckIndices.every(index => plain(rows.find(row => row.id === recipe.idPrefix + index)) === content(index));
  const commandCeiling = source("🧰️framework/🔨️modules/⏱️trace/🧮️memory/🧬️schema/🔣️.json").properties.hostAnswerCeilingBytes.const;
  check("the fixture exceeds the complete contiguous command budget", buffer.length > commandCeiling, { bytes: buffer.length, commandCeiling });
  await clearNote(page);
  const previous = await stored(page);
  const started = Date.now();
  await openFile(page, { name: recipe.fileName, mimeType: "application/json", buffer });
  const opened = await until(page, rows => rows.length === expected.length, 180_000);
  const imported = matches(opened);
  check("paged JSON preserves all block IDs and sampled text", imported, { blocks: opened.length, ms: Date.now() - started });
  if (!imported) return;
  const saved = await persisted(page, previous.digest, 120_000);
  check("the paged document reaches device storage", Boolean(saved.digest && saved.digest !== previous.digest));
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page);
  const restored = await until(page, rows => rows.length === expected.length, 120_000);
  check("the complete paged document survives reload", matches(restored), { blocks: restored.length });
  if (!matches(restored)) return;
  const owner = (await scene(page)).document.id;
  const checkpoint = await stored(page);
  const downloading = page.waitForEvent("download", { timeout: 180000 });
  await page.locator('[id="framework.document.save"]').click({ timeout: 8000 });
  const download = await downloading;
  const savedNotice = page.locator("[data-semio-transient-notice]").filter({ hasText: /^Saved /u }).first();
  await savedNotice.waitFor({ timeout: 10000 });
  check("toolbar Save confirms the delivered file", (await savedNotice.innerText()).includes(recipe.fileName));
  const savedBytes = readFileSync(await download.path());
  const exported = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(savedBytes));
  check("toolbar Save delivers the exact Note filename and schema", download.suggestedFilename() === recipe.fileName &&
    exported.schema === document.schema && savedBytes.length > commandCeiling,
  { file: download.suggestedFilename(), schema: exported.schema, bytes: savedBytes.length });
  check("saved JSON has every block and the sampled text", matches(exported.blocks.map(row => ({ ...row, paragraphs: row.content?.paragraphs }))),
    { blocks: exported.blocks.length });
  const handles = new Map(expected.map(row => [row.id, row.content.handle]));
  check("toolbar Save preserves composed text ownership", exported.blocks.every(row => {
    const handle = row.content?.handle;
    const target = handles.get(row.id);
    return target !== undefined && handle?.childId === target.childId && handle.target?.artifactId === target.target.artifactId &&
      Object.entries(target.target.dialect).every(([key, value]) => handle.target?.dialect?.[key] === value);
  }));
  check("natural Save preserves the active note and device checkpoint", (await scene(page)).document.id === owner &&
    (await stored(page)).digest === checkpoint.digest);
  await newDocument(page);
  const blank = await until(page, rows => rows.length === 0, 30000);
  const fresh = blank.length === 0 && (await scene(page)).document.id !== owner;
  check("a new empty note is active before reimport", fresh, { blocks: blank.length });
  if (!fresh) return;
  await openFile(page, { name: download.suggestedFilename(), mimeType: "application/json", buffer: savedBytes });
  const reopened = await until(page, rows => rows.length === expected.length, 180000);
  check("the downloaded file reopens with the same blocks and text", matches(reopened), { blocks: reopened.length });


} };


/** ⏹️ Cancels a paged file after its first read window and preserves the original note. */
noteJsonDelivery["note-json-paged-cancel"] = { optIn: true, async run(page, { check, expect }) {
  const { recipe, buffer } = pagedNoteFixture();
  const saved = await stored(page);
  await insert(page, "note.checklist", await spot(page, 0.3, 0.3));
  const baseline = await persisted(page, saved.digest);
  const before = (await scene(page)).document;
  await page.evaluate((fileName) => {
    const slice = Blob.prototype.slice;
    Blob.prototype.slice = function (start, end, type) {
      const part = slice.call(this, start, end, type);
      if (this.name !== fileName || start < 1024 * 1024 || window.__noteReleasePagedRead) return part;
      const gate = new Promise((resolve) => {
        window.__noteReleasePagedRead = () => {
          Blob.prototype.slice = slice;
          resolve();
        };
      });
      const read = part.arrayBuffer.bind(part);
      part.arrayBuffer = async () => { await gate; return read(); };
      return part;
    };
  }, recipe.fileName);
  const row = page.locator('[data-semio-task-manager-lane="documentTransfer"]').filter({ hasText: recipe.fileName });
  expect(/notice/u);
  try {
    await openFile(page, { name: recipe.fileName, mimeType: "application/json", buffer });
    await page.waitForFunction(() => typeof window.__noteReleasePagedRead === "function", undefined, { timeout: 90000 });
    await palette(page, "Task Manager", /Task Manager/i);
    const progress = Number(await row.locator("[data-semio-task-manager-progress]").getAttribute("data-semio-task-manager-progress", { timeout: 10000 }));
    check("received at least one read window", progress > 0 && progress < buffer.length, { progress, bytes: buffer.length });
    await row.locator("[data-semio-task-manager-cancel]").click({ timeout: 10000 });
    await row.and(page.locator('[data-semio-task-manager-state="cancelling"]')).waitFor({ timeout: 10000 });
  } finally {
    await page.evaluate(() => window.__noteReleasePagedRead?.());
  }
  await row.waitFor({ state: "detached", timeout: 30000 });
  const notice = await page.locator("[data-semio-transient-notice]").filter({ hasText: /cancel(?:led|ed)/iu }).first().innerText({ timeout: 10000 });
  check("the task reports cancellation", /cancel(?:led|ed)/iu.test(notice), notice);
  const after = (await scene(page)).document;
  const checkpoint = await stored(page);
  check("cancellation preserves the note and its saved checkpoint", after.id === before.id &&
    JSON.stringify(after.blocks) === JSON.stringify(before.blocks) && checkpoint.digest === baseline.digest,
  { before: before.id, after: after.id, saved: checkpoint.digest === baseline.digest });
} };

if (import.meta.main) {
  const reports = [];
  for (const [name, { run }] of Object.entries(noteJsonDelivery)) reports.push(await journey(name, run));
  if (reports.some(report => report.failed || !report.passed || report.faults.length)) process.exitCode = 1;
}
