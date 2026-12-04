import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { mkdir, stat } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["3d"], url: process.argv[2] ?? APPS["3d"].url };
const tag = process.argv[3] ?? "fem-3d-section";
assert.match(tag, /^[a-z0-9-]+$/u);
const out = fileURLToPath(new URL(`./🗑️generated/${tag}`, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });
try {
  await ctx.init();
  await ctx.boot(180000);
  const sectionName = "Verification Section";
  const count = await ctx.groupCount("Sections");
  const section = await ctx.runAction("addSection", { name: sectionName, area: 0.01, "iy|i|inertia": 0.00001, iz: 0.00001, j: 0.00001 }, {
    verify: { pre: () => ctx.groupCount("Sections"), post: async () => await ctx.groupCount("Sections") === count + 1 },
  });
  assert.ok(section.pass, section.observed);
  const assign = value => ctx.editField(app.rows.element, "Section", { keys: ["element.section"], value, group: "Elements" });
  const edited = await assign(sectionName);
  assert.ok(edited.pass, edited.observed);
  assert.ok((await ctx.selectRow(app.rows.element2, { group: "Elements" })).ok, "different member selected");
  assert.ok((await ctx.selectRow(app.rows.element, { group: "Elements" })).ok, "edited member reselected");
  const currentSection = await ctx.field("Section", ["element.section"]);
  assert.ok(currentSection, "section is available after reselection");
  assert.ok(String(await ctx.readField(currentSection)).includes(sectionName), "committed section survives reselection");
  assert.ok(await ctx.solved(120000) >= 0, "section assignment reaches settled Results");
  if (process.argv[4] === "--archive") {
    await mkdir(out, { recursive: true });
    const archive = join(out, "section.semio-archive");
    const downloading = ctx.page.waitForEvent("download", { timeout: 60000 }).catch(() => null);
    const exported = await ctx.runAction("exportDocument", {});
    assert.ok(exported.pass, exported.observed);
    const download = await downloading;
    assert.ok(download, "document archive download starts");
    await download.saveAs(archive);
    const bytes = (await stat(archive)).size;
    assert.ok(bytes > 0, "section archive contains data");
    const replaced = await assign("HEA 200");
    assert.ok(replaced.pass, replaced.observed);
    const imported = await ctx.importFile(archive);
    assert.ok(imported.ok, imported.why);
    assert.ok(await ctx.until(async () => {
      if (!(await ctx.selectRow(app.rows.element, { group: "Elements" })).ok) return false;
      const field = await ctx.field("Section", ["element.section"]);
      return field && String(await ctx.readField(field)).includes(sectionName);
    }, 90000, 300) >= 0, "reopened archive restores the edited member section");
    assert.ok(await ctx.solved(120000) >= 0, "reopened model reaches settled Results");
    console.log(JSON.stringify({ sectionName, replaced: "HEA 200", bytes, caption: await ctx.caption() }));
  }
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
  console.log(edited.observed);
} finally {
  await browser.close();
}
