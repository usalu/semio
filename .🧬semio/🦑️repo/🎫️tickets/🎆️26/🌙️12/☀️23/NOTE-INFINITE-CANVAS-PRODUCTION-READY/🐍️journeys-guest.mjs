/** 📦️ What the next guest changes: photo import, group, ungroup and reorder, delete all in a big note, New, Import and reload,
 * and what an emptied note shows next. */
import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import { blockElement, blocks, byId, clearNote, deliver, focusCanvas, insert, mod, openFile, palette, persisted, plain, ready, scene, select, settled, spot, stored, until, url, utility, importDocument, newDocument } from "./🐍️journey-lib.mjs";

const reload = async (page) => {
  await persisted(page, "", 20000);
  await page.reload({ waitUntil: "domcontentloaded" });
  await ready(page);
};

async function write(page, at, words) {
  const before = await blocks(page);
  await insert(page, "text", at);
  await page.keyboard.type(words);
  await page.keyboard.press(`${mod}+Enter`);
  const all = await until(page, (now) => now.some((block) => plain(block) === words));
  await settled(page);
  return all.find((block) => !byId(before, block.id));
}

const holds = async (page, words) => (await until(page, (all) => all.some((block) => plain(block) === words), 15000)).some((block) => plain(block) === words);
const picture = (width, height) => sharp({ create: { width, height, channels: 3, background: "#c03030" } }).composite([{ input: { create: { width: Math.round(width / 2), height, channels: 3, background: "#3050c0" } }, left: 0, top: 0 }]);
const texts = async (page) => (await blocks(page)).map(plain).filter(Boolean);
const order = async (page) => (await scene(page)).document.blocks.map((block) => plain(block));

/** 🗂️ The note that was replaced is still listed under recent documents and opens with its content. */
async function previousOpens(page, check, label, matches) {
  const band = page.locator("[data-semio-recent-documents]");
  const listed = await band.waitFor({ timeout: 10000 }).then(() => band.locator("option").count(), () => 0);
  check(`${label}: the previous note is listed under recent documents`, listed >= 1, listed);
  let found = false;
  for (let index = 0; index < listed && !found; index += 1) {
    await band.locator("select").selectOption({ index });
    await band.getByRole("button", { name: /^(Open|Öffnen)$/ }).click();
    found = matches(await until(page, matches, 8000));
  }
  check(`${label}: it opens with its content`, found, await texts(page));
}

/** ✍️ Two text blocks as the content that must not get lost; answers the exact document. */
async function content(page) {
  await clearNote(page);
  await write(page, await spot(page, 0.25, 0.3), "precious one");
  const before = await stored(page);
  await write(page, await spot(page, 0.6, 0.55), "precious two");
  await persisted(page, before.digest);
  return (await texts(page)).sort().join("|");
}

const chooseExample = async (page, name) => {
  await page.getByRole("combobox", { name: /^(Example|Beispiel)/ }).first().click();
  await page.getByRole("option", { name }).click();
};

export const guest = {
  "example-preserves-empty-history": {
    async run(page, { check }) {
      await content(page);
      const original = await blocks(page);
      const originalIds = original.map(block => block.id).sort().join("|");
      const originalNotes = all => all.length === 2 && all.map(block => block.id).sort().join("|") === originalIds &&
        all.map(plain).sort().join("|") === "precious one|precious two";
      const blank = all => all.length === 0;
      const sample = all => all.length >= 10;
      let before = await stored(page);
      await chooseExample(page, /^(No example|Kein Beispiel)$/);
      const blanked = await until(page, blank, 30000);
      check("the existing note becomes blank", blank(blanked));
      if (!blank(blanked)) return;
      const blankSave = await persisted(page, before.digest, 45000);
      check("the blank replacement reaches device storage", blankSave.digest !== before.digest);
      await chooseExample(page, "Demo");
      const open = await until(page, sample, 30000);
      check("a sample opens over the blank note", sample(open));
      if (!sample(open)) return;
      const sampleSave = await persisted(page, blankSave.digest, 45000);
      check("the sample replacement reaches device storage", sampleSave.digest !== blankSave.digest);
      await focusCanvas(page);
      await page.keyboard.press(mod + "+z");
      check("the first undo restores the blank state", blank(await until(page, blank, 30000)));
      await focusCanvas(page);
      before = await stored(page);
      await page.keyboard.press(mod + "+z");
      const undone = await until(page, originalNotes, 30000);
      check("the second undo restores both original blocks", originalNotes(undone), await texts(page));
      if (!originalNotes(undone)) return;
      const save = await persisted(page, before.digest, 45000);
      check("both restored blocks reach device storage", save.digest !== before.digest);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      check("both original blocks survive reload", originalNotes(await until(page, originalNotes, 30000)));
    },
  },

  "replace-keeps-everything": {
    async run(page, { check, shot, out }) {
      const blank = /^(No example|Kein Beispiel)$/;
      const hasBoth = all => all.length === 2 && all.map(plain).sort().join("|") === "precious one|precious two";
      const back = async (label, replacedDigest) => {
        await focusCanvas(page);
        await page.keyboard.press(mod + "+z");
        const restored = await until(page, hasBoth, 30000);
        check(label + ": one undo brings the whole note back", hasBoth(restored), await texts(page));
        if (!hasBoth(restored)) return;
        const saved = await persisted(page, replacedDigest, 45000);
        check(label + ": the restored note is saved", saved.digest !== replacedDigest, saved.records);
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page);
        const reloaded = await until(page, hasBoth, 30000);
        check(label + ": the whole note survives reload", hasBoth(reloaded), await texts(page));
      };
      const replace = async (label, action, matches) => {
        await content(page);
        const before = await stored(page);
        await action();
        const replaced = await until(page, matches, 30000);
        check(label + ": the note is replaced", matches(replaced), replaced.length);
        if (!matches(replaced)) return;
        const saved = await persisted(page, before.digest, 45000);
        check(label + ": the replacement is saved", saved.digest !== before.digest, saved.records);
        await back(label, saved.digest);
      };
      const isSample = all => all.length >= 10 && !all.some(block => /^precious /.test(plain(block)));
      const isBlank = all => all.length === 0;
      await chooseExample(page, blank);
      const initialBlank = await until(page, isBlank, 30000);
      check("the example chooser switches to a blank note", isBlank(initialBlank), initialBlank.length);
      const activateDemo = async () => {
        await palette(page, "Set Active", /^Set Active Example…/);
        await page.locator('[id^="command-"][id$="-execute"]').first().click();
      };
      const prepareDemo = async label => {
        await activateDemo();
        const selected = await until(page, isSample, 30000);
        check(label, isSample(selected), selected.length);
      };
      await replace("sample over content", () => chooseExample(page, "Demo"), isSample);
      await prepareDemo("the sample is active before choosing the blank example");
      await replace("blank example over content", () => chooseExample(page, blank), isBlank);

      await replace("Set Active Example", activateDemo, isSample);

      await prepareDemo("the sample is active before testing replacement across reload");
      await content(page);
      const before = await stored(page);
      await chooseExample(page, blank);
      const blanked = await until(page, isBlank, 30000);
      check("the note is blank before reload", isBlank(blanked), blanked.length);
      const saved = await persisted(page, before.digest, 45000);
      check("the blank replacement is saved before reload", saved.digest !== before.digest, saved.records);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      check("the replacement survives reload", isBlank(await until(page, isBlank, 30000)));
      await back("replaced and reloaded before undo", saved.digest);
      await shot(page, "undo-after-replace");

      await content(page);
      const stranger = await page.context().browser().newContext({ viewport: { width: 1600, height: 1000 }, locale: "en-US", acceptDownloads: true });
      const other = await stranger.newPage();
      await other.goto(url);
      await ready(other);
      const download = other.waitForEvent("download", { timeout: 30000 });
      await palette(other, "Export Document", /^Export Document/);
      const foreign = join(out, "foreign.semio-archive");
      await (await download).saveAs(foreign);
      await stranger.close();
      await importDocument(page, foreign);
      await until(page, (all) => all.length >= 10, 20000);
      check("Import Document over content shows the imported note", (await blocks(page)).length >= 10, (await blocks(page)).length);
      await previousOpens(page, check, "Import Document", hasBoth);

      await content(page);
      await newDocument(page);
      const confirmation = page.getByRole("alertdialog").filter({ has: page.locator('[id="framework.document.new.proceed"]') });
      await confirmation.locator('[id="framework.document.new.proceed"]').click({ timeout: 8000 });
      const newNote = await until(page, isBlank, 30000);
      check("New shows an empty note", isBlank(newNote), newNote.length);
      await previousOpens(page, check, "New", hasBoth);
      await shot(page, "previous-reopened");
    },
  },

  "photo-import": {
    async run(page, { check, shot }) {
      const transparent = await sharp({ create: { width: 200, height: 100, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } }).composite([{ input: { create: { width: 100, height: 100, channels: 4, background: "#3050c0" } }, left: 0, top: 0 }]).png().toBuffer();
      const huge = await sharp(randomBytes(3000 * 2000 * 3), { raw: { width: 3000, height: 2000, channels: 3 } }).jpeg({ quality: 92 }).toBuffer();
      const cases = [
        ["JPEG with EXIF rotation", "photo.jpg", "image/jpeg", await picture(400, 200).withMetadata({ orientation: 6 }).jpeg().toBuffer(), "portrait"],
        ["PNG with transparency", "clear.png", "image/png", transparent, "landscape"],
        ["GIF", "photo.gif", "image/gif", await picture(200, 100).gif().toBuffer(), "landscape"],
        ["WebP", "photo.webp", "image/webp", await picture(200, 100).webp().toBuffer(), "landscape"],
        [`photo of ${(huge.length / 1e6).toFixed(1)} MB`, "huge.jpg", "image/jpeg", huge, "landscape"],
      ];
      const ways = {
        drop: async (name, type, bytes, at) => deliver(page, "drop", { files: [{ name, type, base64: bytes.toString("base64") }] }, at),
        paste: async (name, type, bytes) => deliver(page, "paste", { files: [{ name, type, base64: bytes.toString("base64") }] }),
        "image tool": async (name, type, bytes, at) => {
          await utility(page, "Image", "Bild");
          const chooser = page.waitForEvent("filechooser", { timeout: 8000 });
          await page.mouse.click(at.x, at.y);
          await (await chooser).setFiles({ name, mimeType: type, buffer: bytes });
          await utility(page, "Direct", "Direkt");
        },
      };
      for (const [way, add] of Object.entries(ways)) {
        await clearNote(page);
        for (const [index, [label, name, type, bytes, shape]] of cases.entries()) {
          const before = await blocks(page);
          try {
            await add(name, type, bytes, await spot(page, 0.1 + (index % 3) * 0.3, 0.2 + Math.floor(index / 3) * 0.4));
          } catch (error) {
            check(`${way}: ${label} can be handed over`, false, String(error.message).slice(0, 200));
            continue;
          }
          const made = (await until(page, (all) => all.length > before.length, 90000)).find((block) => !byId(before, block.id));
          const notices = (await page.locator("[data-semio-transient-notice]").allInnerTexts()).filter((text) => !/Opening|Beispiel/.test(text));
          check(`${way}: ${label} becomes an image block`, made?.kind === "image", { kind: made?.kind, widget: made?.widget, notices });
          if (made?.kind !== "image") continue;
          const painted = await blockElement(page, made.id).locator("img").evaluate((img) => [img.naturalWidth, img.naturalHeight]).catch(() => null);
          check(`${way}: ${label} is painted`, painted?.[0] > 0, painted);
          check(`${way}: ${label} keeps its ${shape} shape`, shape === "portrait" ? made.height > made.width : made.width > made.height, [made.width, made.height]);
          await settled(page);
        }
        const count = (await blocks(page)).length;
        await reload(page);
        check(`${way}: the pictures are there after a reload`, (await until(page, (all) => all.length === count, 90000)).length === count, [count, (await blocks(page)).length]);
        await shot(page, `photos-${way}`);
      }
    },
  },

  "import-large-files": {
    async run(page, { check, shot, out, expect }) {
      const png = await sharp(randomBytes(450 * 450 * 3), { raw: { width: 450, height: 450, channels: 3 } }).png().toBuffer();
      const words = "A line of the large text file with several words in it.\n".repeat(11000);
      for (const [label, name, type, buffer] of [[`picture of ${Math.round(png.length / 1000)} KB`, "large.png", "image/png", png], [`text of ${Math.round(words.length / 1000)} KB`, "large.txt", "text/plain", Buffer.from(words)]]) {
        await clearNote(page);
        const file = join(out, name);
        writeFileSync(file, buffer);
        const started = Date.now();
        try {
          await openFile(page, file);
        } catch (error) {
          check(`File, Import accepts a ${label}`, false, String(error.message).slice(0, 200));
          continue;
        }
        let all = [], notices = [];
        while (Date.now() - started < 90000) {
          all = await blocks(page);
          notices = (await page.locator("[data-semio-transient-notice]").allInnerTexts()).filter((text) => !/Beispiel|Demo/.test(text));
          if (all.length || notices.length) break;
          await page.waitForTimeout(200);
        }
        if (notices.length) expect(/notice .*No editor for .* is available/u);
        check(`File, Open of a ${label} arrives or says why not`, all.length > 0 || notices.length > 0, { blocks: all.length, notices, ms: Date.now() - started });
        const busy = await page.locator("progress, [data-semio-command-stall]").count();
        check(`File, Import of a ${label} does not stay busy`, busy === 0, busy);
        await focusCanvas(page);
        const had = (await blocks(page)).length;
        await insert(page, "math", await spot(page, 0.85, 0.85)).catch(() => null);
        check(`an edit works after importing the ${label}`, (await until(page, (now) => now.length > had, 30000)).length > had, [had, (await blocks(page)).length]);
        await shot(page, name);
      }
    },
  },

  "group-reorder": {
    async run(page, { check, shot }) {
      await clearNote(page);
      for (const [index, words] of ["one", "two", "three"].entries()) await write(page, await spot(page, 0.15 + index * 0.27, 0.2 + index * 0.2), words);
      const all = async () => {
        await focusCanvas(page);
        await page.keyboard.press(`${mod}+a`);
        await page.waitForTimeout(800);
      };
      await all();
      await page.keyboard.press(`${mod}+g`);
      const grouped = await until(page, (now) => now.some((block) => block.kind === "group"), 15000);
      check("three blocks group", grouped.some((block) => block.kind === "group" && block.children.length === 3), grouped.map((block) => block.kind));
      await reload(page);
      check("the group survives a reload", (await until(page, (now) => now.some((block) => block.kind === "group"), 15000)).some((block) => block.kind === "group"));
      await all();
      await page.keyboard.press(`${mod}+Shift+g`);
      check("it ungroups", !(await until(page, (now) => !now.some((block) => block.kind === "group"), 15000)).some((block) => block.kind === "group"));
      await focusCanvas(page);
      await page.keyboard.press("Escape");
      const one = (await blocks(page)).find((block) => plain(block) === "one");
      for (const [key, expected, label] of [[`${mod}+Shift+]`, ["two", "three", "one"], "to front"], [`${mod}+Shift+[`, ["one", "two", "three"], "to back"], [`${mod}+]`, ["two", "one", "three"], "forward"], [`${mod}+[`, ["one", "two", "three"], "backward"]]) {
        await select(page, one.id);
        await page.keyboard.press(key);
        await settled(page);
        check(`one block moves ${label}`, JSON.stringify(await order(page)) === JSON.stringify(expected), await order(page));
      }
      await shot(page, "grouped");
    },
  },

  "delete-all-big": {
    async run(page, { check }) {
      await clearNote(page);
      const block = (index) => ({ kind: "text", id: `big-${index}`, name: `Block ${index}`, x: (index % 20) * 200, y: Math.floor(index / 20) * 60, width: 180, height: 40, rotation: 0, visible: true, locked: false, paragraphs: [{ runs: [{ text: `Block ${index} ${"word ".repeat(40)}` }] }], fontSize: 14, fontWeight: "normal", align: "left" });
      for (let start = 0; start < 600; start += 100) {
        const had = (await blocks(page)).length;
        await deliver(page, "paste", { strings: { "application/x-semio-ink+json": JSON.stringify({ schema: "ink.clipboard", blocks: Array.from({ length: 100 }, (_, index) => block(start + index)) }) } });
        if ((await until(page, (all) => all.length > had, 60000)).length === had) break;
      }
      const count = (await blocks(page)).length;
      check("a note of 600 text blocks is built", count === 600, count);
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(1500);
      await page.keyboard.press("Delete");
      check("delete all empties it", (await until(page, (all) => all.length === 0, 60000)).length === 0, (await blocks(page)).length);
      await page.keyboard.press(`${mod}+z`);
      check("undo brings all back", (await until(page, (all) => all.length === count, 60000)).length === count, (await blocks(page)).length);
      await page.keyboard.press(`${mod}+Shift+z`);
      await until(page, (all) => all.length === 0, 60000);
      await reload(page);
      await page.waitForTimeout(5000);
      check("it stays empty after a reload", (await blocks(page)).length === 0, (await blocks(page)).length);
    },
  },

  "new-and-emptied": {
    async run(page, { check, shot }) {
      await clearNote(page);
      await reload(page);
      await page.waitForTimeout(5000);
      check("an emptied note stays empty after a reload, the sample does not come back", (await blocks(page)).length === 0, (await blocks(page)).length);
      await write(page, await spot(page, 0.3, 0.3), "old note");
      await persisted(page);
      await newDocument(page);
      const question = page.getByRole("alertdialog").filter({ has: page.locator('[id="framework.document.new.proceed"]') });
      await question.locator('[id="framework.document.new.keep"]').click({ timeout: 8000 });
      check("keeping the current note preserves its edits", (await texts(page)).includes("old note"));
      await newDocument(page);
      await question.locator('[id="framework.document.new.proceed"]').click({ timeout: 8000 });
      const empty = await until(page, (items) => items.length === 0, 15000);
      check("confirming New gives an empty note", empty.length === 0, await texts(page));
      await write(page, await spot(page, 0.6, 0.6), "new note");
      await reload(page);
      check("only the new note is shown after a reload", await holds(page, "new note") && !(await texts(page)).includes("old note"), await texts(page));
      check("the old note is offered", (await page.locator("[data-semio-recent-documents] option").count()) >= 1);
      await shot(page, "new");
    },
  },

  "import-and-reload": {
    async run(page, { check, shot, out }) {
      await clearNote(page);
      await write(page, await spot(page, 0.3, 0.3), "kept in the archive");
      const pending = page.waitForEvent("download", { timeout: 30000 });
      await palette(page, "Export Document", /^Export Document/);
      const archive = join(out, "note.semio-archive");
      await (await pending).saveAs(archive);
      await clearNote(page);
      await write(page, await spot(page, 0.5, 0.5), "written later");
      await openFile(page, archive);
      check("the imported note is shown", await holds(page, "kept in the archive"), await texts(page));
      await reload(page);
      check("and still after a reload", await holds(page, "kept in the archive"), await texts(page));
      await write(page, await spot(page, 0.7, 0.7), "edited after import");
      await reload(page);
      check("an edit after the import survives a reload", await holds(page, "edited after import"), await texts(page));
      await shot(page, "imported");
    },
  },
};
