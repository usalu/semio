import "./setup.ts";
import { assert, runJourneys, text, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, catalogueSize, stock, type Language } from "./demo-stock.ts";
import { writeMedia } from "./media.ts";
import { definitionOf } from "./typology-oracle.ts";
import { close, open, tableRows } from "./ui.ts";
import { resetFilters, showModules } from "./table.ts";

/** 🎛️ (f) Controls: labels of the active language, filter typing, one slider drag undone by exactly one undo, every editor shortcut, restocking, stopping and continuing geometry, representation switch and looking through a photo; the timings of first content, filter typing, slider response and undo are written into the verdicts in milliseconds. English and German.
 * Usage (from the repository root, editor served on 6081): `bun <this file> [en|de ...]`. */

const media = writeMedia();

async function journey(browser: Browser, language: Language) {
  const editor = await open(browser, language);
  const { page, eventually, settle } = editor;
  const step = (name: string, run: () => Promise<Record<string, unknown>>) => editor.step(name, async () => { await resetFilters(page, editor.pool()); return run(); });
  const t = text[language];
  const l = {
    en: { headers: ["Picture", "Name", "Curated", "Availability", "Dimensions", "Mass", "Typology", "Module"], allModules: "All modules", restock: "Restock From Catalogue", total: "Curated total", stopped: "Geometry computation was stopped", resume: "Continue", look: "Look through", leave: "Leave photo view", representations: "Representations", photos: "Photos", activate: "Show", delete: "Delete", shown: "shown", discard: "Discard changes" },
    de: { headers: ["Bild", "Name", "Kuratiert", "Verfügbarkeit", "Maße", "Masse", "Typologie", "Modul"], allModules: "Alle Module", restock: "Bestand aus Katalog auffüllen", total: "Kuratiert gesamt", stopped: "Die Geometrieberechnung wurde angehalten", resume: "Fortsetzen", look: "Durch das Foto blicken", leave: "Fotoansicht verlassen", representations: "Darstellungen", photos: "Fotos", activate: "Anzeigen", delete: "Löschen", shown: "angezeigt", discard: "Änderungen verwerfen" },
  }[language];
  const slab = byId("wood-slabs-clt-160-5s"), beam = byId("wood-beams-gl24h-100x400");
  const timingsMs: Record<string, number> = { firstContent: editor.firstContentMs, ready: editor.readyMs };
  const until = async (done: () => Promise<boolean>, what: string, timeout = 30_000) => {
    const started = Date.now();
    while (!(await done())) {
      assert.ok(Date.now() - started < timeout, `${what} did not happen within ${timeout} ms`);
      await page.waitForTimeout(10);
    }
    return Date.now() - started;
  };
  const neutral = () => page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  const chord = async (keys: string) => { await page.keyboard.press(keys); await settle(1200); };
  const listed = () => editor.pool().locator("tbody tr[data-row-id]").evaluateAll(rows => rows.map(row => row.getAttribute("data-row-id") ?? ""));
  const curatedOf = async (id: string) => Number(await editor.row(id).getByRole("spinbutton").first().inputValue());
  const look = async () => (await editor.node("sourcing-image-look").innerText()).trim();
  const gone = (name: string) => eventually(async () => assert.equal(await editor.details().getByRole("button", { name: `${l.delete}: ${name}`, exact: true }).count(), 0, `${name} is still a representation`), 30_000);
  const discard = async () => {
    const reloaded = page.waitForEvent("load", { timeout: 60_000 });
    await page.locator("#s-browser-document-reset").click();
    await page.getByRole("button", { name: l.discard, exact: true }).click();
    await reloaded;
    await editor.ready();
  };
  const attachedPhoto = (name: string) => editor.images().filter({ hasText: name });
  try {
    await step("window, column, filter and button labels are in the active language", async () => {
      for (const name of [t.pool, t.curated, t.preview, t.details, t.grid]) assert.equal(await page.getByRole("tabpanel", { name, exact: true }).count(), 1, `window ${name} missing`);
      const headers = (await editor.pool().locator("th").allInnerTexts()).map(header => header.replace(/\s*[↑↓]\s*$/u, "").trim()).filter(Boolean);
      assert.deepEqual(headers, l.headers);
      await showModules(page);
      assert.equal(await editor.pool().getByRole("button", { name: l.allModules, exact: true }).count(), 1);
      assert.equal((await page.locator('[id$="/sourcing-pool-restock"]').innerText()).trim(), l.restock);
      assert.ok((await editor.node("sourcing-curated-total").innerText()).includes(l.total), "curated total is not labelled");
      await editor.select(slab.id);
      const sections = await editor.sections();
      for (const title of [l.representations, l.photos]) assert.ok(sections.includes(title), `section ${title} missing in ${sections}`);
      return { headers, sections };
    });
    await step("typing into the search filters the pool", async () => {
      const search = editor.pool().getByRole("textbox", { name: t.search, exact: true });
      const expected = stock.filter(row => [row.en, row[language]].some(name => name.toLowerCase().includes("ipe"))).map(row => row.id).sort();
      await search.click();
      await search.pressSequentially("ip");
      await settle(800);
      const started = Date.now();
      await search.press("e");
      await until(async () => (await listed()).sort().join() === expected.join(), "the rows matching ipe");
      timingsMs.filterTyping = Date.now() - started;
      await search.fill("");
      await eventually(async () => assert.equal((await listed()).length, stock.length), 30_000);
      return { expected, milliseconds: timingsMs.filterTyping };
    });
    await step("dragging a slider previews while dragging and is taken back by exactly one undo", async () => {
      await editor.select(slab.id);
      await editor.reveal("sourcing-field-length-slider");
      const label = definitionOf(slab).fields.find((field: { name: string }) => field.name === "length").label[language] as string;
      assert.equal(await editor.details().getByRole("slider", { name: label, exact: true }).count(), 1, `no slider named ${label}`);
      const slider = editor.node("sourcing-field-length-slider");
      const thumb = (await slider.locator('[data-slot="slider-thumb"]').boundingBox())!;
      const track = (await slider.locator('[data-slot="slider-track"]').boundingBox())!;
      const before = { dimensions: await editor.dimensions(slab.id), value: await editor.value("sourcing-field-length") };
      const y = thumb.y + thumb.height / 2;
      const thumbShare = (thumb.x + thumb.width / 2 - track.x) / track.width;
      const target = track.x + track.width * (thumbShare > 0.5 ? 0.2 : 0.8);
      await page.mouse.move(thumb.x + thumb.width / 2, y);
      await page.mouse.down();
      const started = Date.now();
      let previewed = "";
      try {
        await page.mouse.move(target, y, { steps: 12 });
        await until(async () => (previewed = await editor.dimensions(slab.id)) !== before.dimensions, "a preview of the dragged length");
        timingsMs.sliderResponse = Date.now() - started;
      } finally {
        await page.mouse.up();
      }
      await eventually(async () => assert.notEqual(await editor.value("sourcing-field-length"), before.value, "the drag did not change the length"), 60_000);
      await eventually(async () => assert.equal(await editor.readout("sourcing-field-length"), await editor.value("sourcing-field-length"), "the slider shows another length than the committed one"), 60_000);
      const after = { dimensions: await editor.dimensions(slab.id), value: await editor.value("sourcing-field-length") };
      await neutral();
      const undone = Date.now();
      await page.keyboard.press("ControlOrMeta+z");
      await until(async () => (await editor.dimensions(slab.id)) === before.dimensions, "one undo restoring the length before the drag");
      timingsMs.undo = Date.now() - undone;
      await settle(1500);
      assert.equal(await editor.value("sourcing-field-length"), before.value, "one undo left another length");
      await editor.history("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await editor.value("sourcing-field-length"), after.value, "one redo did not bring the dragged length back"), 30_000);
      await editor.history("ControlOrMeta+z");
      return { before, previewed, after, milliseconds: { sliderResponse: timingsMs.sliderResponse, undo: timingsMs.undo } };
    });
    await step("the a and Shift+A shortcuts curate one more and one less of the selected object", async () => {
      await editor.select(beam.id);
      const before = await curatedOf(beam.id);
      await chord("a");
      await chord("a");
      await eventually(async () => assert.equal(await curatedOf(beam.id), before + 2, "a did not curate"));
      await chord("Shift+A");
      await eventually(async () => assert.equal(await curatedOf(beam.id), before + 1, "Shift+A did not curate one less"));
      return { before, after: before + 1 };
    });
    for (const key of ["Delete", "Backspace"]) {
      await step(`the ${key} shortcut removes the selected object from the curation`, async () => {
        await editor.select(beam.id);
        if ((await curatedOf(beam.id)) === 0) await chord("a");
        await eventually(async () => assert.ok((await curatedOf(beam.id)) > 0, "nothing curated to remove"));
        await chord(key);
        await eventually(async () => assert.equal(await curatedOf(beam.id), 0, `${key} did not remove it`));
        return {};
      });
    }
    await step("restocking lists the whole catalogue and keeps the curated counts; discarding the local changes restores the demo stock", async () => {
      await editor.select(beam.id);
      await chord("a");
      const started = Date.now();
      await page.locator('[id$="/sourcing-pool-restock"]').click();
      await until(async () => (await tableRows(editor.pool())) === catalogueSize, `${catalogueSize} pool rows`, 150_000);
      const milliseconds = Date.now() - started;
      assert.equal(await curatedOf(beam.id), 1, "restock lost the curated count");
      timingsMs.restock = milliseconds;
      await discard();
      await eventually(async () => assert.deepEqual((await listed()).sort(), stock.map(row => row.id).sort(), "discarding did not restore the demo stock"), 150_000);
      return { rows: catalogueSize, milliseconds };
    });
    let length = 18;
    for (const way of ["button", "g shortcut"] as const) {
      await step(`running geometry can be stopped, stays stopped and is continued by the ${way}`, async () => {
        await editor.select(slab.id);
        await editor.reveal("sourcing-field-length");
        const input = await editor.control("sourcing-field-length");
        const cancel = editor.preview().locator('[id*="framework.operation."][id$=".cancel"]').first();
        await input.fill(String(Number(length.toFixed(1))));
        length -= 0.2;
        await input.press("Enter");
        if (!(await cancel.waitFor({ state: "visible", timeout: 5_000 }).then(() => true, () => false))) {
          assert.equal(await editor.node("sourcing-preview-geometry").count(), 0, "the geometry job is still running and offers no Cancel control");
          assert.ok((await editor.preview().locator("canvas").count()) > 0, "no geometry is shown");
          return { finishedBeforeProgressWasDue: true };
        }
        assert.equal(await editor.pool().locator('[id*="framework.operation."][id$=".cancel"]').count(), 0, "the Pool offers a Cancel for the geometry job");
        await cancel.click();
        const status = editor.node("sourcing-preview-geometry");
        await until(async () => (await status.count()) > 0 ? (await status.innerText()).includes(l.stopped) : (await cancel.count()) === 0, "the preview does not say the computation was stopped");
        if (await status.count() === 0) {
          assert.ok((await editor.preview().locator("canvas").count()) > 0, "the cancelled preview shows no geometry");
          return { previewObjectFinishedBeforeCancel: true };
        }
        await settle(4000);
        assert.ok((await status.innerText()).includes(l.stopped), "the stopped computation restarted by itself");
        const resume = editor.node("sourcing-preview-resume");
        assert.equal((await resume.innerText()).trim(), l.resume);
        const started = Date.now();
        if (way === "button") await resume.click();
        else {
          await neutral();
          await page.keyboard.press("g");
        }
        await until(async () => (await editor.node("sourcing-preview-geometry").count()) === 0 && (await editor.preview().locator("canvas").count()) > 0, "the finished geometry", 180_000);
        return { milliseconds: Date.now() - started };
      });
    }
    await step("an attached model and the parametric representation can be switched", async () => {
      await editor.persist();
      await editor.select(beam.id);
      await editor.section(l.representations);
      const parametric = await editor.picture();
      await editor.attach(media.glb);
      await eventually(async () => assert.ok((await editor.text()).includes(`box.glb (${l.shown})`)), 30_000);
      const model = await editor.picture();
      assert.notEqual(model.hash, parametric.hash, "the model looks like the parametric object");
      await editor.press("sourcing-representation-parametric-activate");
      assert.equal((await editor.picture()).hash, parametric.hash, "switching back did not restore the parametric picture");
      await editor.details().getByRole("button", { name: `${l.activate}: box.glb`, exact: true }).click();
      await eventually(async () => assert.ok((await editor.text()).includes(`box.glb (${l.shown})`)), 30_000);
      return { parametric, model };
    });
    for (const [keys, file, path] of [["ControlOrMeta+Delete", "box.glb", null], ["ControlOrMeta+Backspace", "cloud.ply", media.ply]] as const) {
      await step(`the ${keys} shortcut deletes the shown representation`, async () => {
        await editor.select(beam.id);
        await editor.section(l.representations);
        if (path) await editor.attach(path);
        await eventually(async () => assert.ok((await editor.text()).includes(`${file} (${l.shown})`), `${file} is not shown`), 30_000);
        await neutral();
        await chord(keys);
        await gone(file);
        return { file };
      });
    }
    await step("the l shortcut looks through the selected photo and leaves it again", async () => {
      await editor.select(beam.id);
      await editor.section(l.photos);
      await editor.attach(media.jpeg);
      await eventually(async () => assert.equal(await attachedPhoto("site.jpg").count(), 1), 30_000);
      await editor.pickImage("site.jpg");
      assert.equal(await look(), l.look);
      const outside = await editor.picture();
      await chord("l");
      await eventually(async () => assert.equal(await look(), l.leave, "l did not look through the photo"), 15_000);
      const through = await editor.picture();
      assert.notEqual(through.hash, outside.hash, "looking through did not move the view");
      await chord("l");
      await eventually(async () => assert.equal(await look(), l.look, "l did not leave the photo view"), 15_000);
      return { outside, through };
    });
    for (const [keys, file, path] of [["Shift+Delete", "site.jpg", null], ["Shift+Backspace", "checker.png", media.png]] as const) {
      await step(`the ${keys} shortcut deletes the selected photo`, async () => {
        await editor.select(beam.id);
        await editor.section(l.photos);
        if (path) await editor.attach(path);
        await eventually(async () => assert.equal(await attachedPhoto(file).count(), 1, `${file} is not attached`), 30_000);
        await editor.pickImage(file);
        await chord(keys);
        await eventually(async () => assert.equal(await attachedPhoto(file).count(), 0, `${file} is still attached`), 30_000);
        return { file };
      });
    }
    await step("timings in milliseconds: first content, filter typing, slider response, undo", async () => {
      for (const name of ["firstContent", "filterTyping", "sliderResponse", "undo"]) assert.ok(Number.isFinite(timingsMs[name]), `${name} was not measured`);
      return { timingsMs };
    });
  } finally {
    await close(editor);
  }
}

await runJourneys("controls", journey);
