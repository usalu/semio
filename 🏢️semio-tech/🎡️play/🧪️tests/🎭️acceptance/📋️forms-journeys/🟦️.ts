/** 📋️ Acceptance journeys of the Forms plugin in a running Play pane, each in English and German, each from an empty browser
 * profile, with a picture per step and no console error. Selectors live in `🧰️driver`, texts and data in the fixture. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import commandStall from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/⏱️command-stall/🔣️.json" with { type: "json" };
import { largeForm } from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🐘️scale/🏭️generator/🟦️.ts";
import windowImage from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🧪️tests/🧫️fixtures/🖼️resource.json" with { type: "json" };
import answerValidation from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/✅️validation/🔣️answers.json" with { type: "json" };
import choiceSearch from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🧪️tests/🧫️fixtures/🔣️choice-search.json" with { type: "json" };
import choiceReferences from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🔣️references.json" with { type: "json" };
import matrixColumns from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🧪️tests/🧫️fixtures/🔣️matrix-columns.json" with { type: "json" };
import tableImportFeedback from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-table-file/🧪️tests/🔬️unit/🔣️feedback.json" with { type: "json" };
import { responseReport } from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/📊️report/🟦️.ts";
import { THEME_BACKGROUNDS, themeAccent, themeContrast } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎨️ThemeScopeHost/🌈️scope/🟦️.ts";
import { writeLaunchLink } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/🟦️.ts";
import { backup, calculationForm, everyKindForm, expect, Forms, test, journeyForm, journeys, localize, parseCsv, percentile, quizForm, repository, signatureForm, template, type Language } from "./🧰️driver/🟦️.ts";

const JOURNEY_TIMEOUT_MS = 240_000;
const TALL = { width: 1440, height: 2600 };
const MAX_FILE_BYTES = 640 * 1024;
const BULK_RESPONSES = 500;
const sorted = (values: readonly string[]) => [...values].sort();

for (const { browser: locale, language } of journeys.locales as { browser: string; language: Language }[]) test.describe(`forms ${locale} journeys`, () => {
  test.use({ locale, viewport: { width: 1440, height: 900 } });
  test.describe.configure({ timeout: JOURNEY_TIMEOUT_MS });

  test("build a form from nothing", async ({ page }, info) => {
    await page.setViewportSize(TALL);
    const forms = new Forms(page, language, info), questions = new Map<string, string>();
    let first = "", second = "";
    await forms.step("open", () => forms.open());
    await forms.step("start empty", async () => { await forms.clearSteps(); await forms.expectTotals(0, 0); });
    await forms.step("title", () => forms.property("forms-play-inspector.title.control", journeys.form.title[language]));
    await forms.step("two pages", async () => {
      first = await forms.addStep();
      second = await forms.addStep();
      await forms.expectTotals(2, 0);
    });
    await forms.step("every question kind", async () => {
      for (const kind of journeys.questionKinds) questions.set(kind, await forms.addQuestion(first, kind));
      await forms.expectTotals(2, journeys.questionKinds.length);
    });
    await forms.step("labels required and options", async () => {
      await forms.select(forms.block(questions.get("single")!));
      await forms.property("forms-play-inspector.question.label.control", journeys.form.definition.steps[0]!.blocks[1]!.label[language]);
      await forms.node("forms-play-inspector.question.required.control").click();
      const options = () => forms.scope.locator('[data-ui-node-key^="forms-play-inspector.option."]').evaluateAll(rows => new Set(rows.map(row => row.getAttribute("data-ui-node-key")!.split(".")[2])).size);
      const add = await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.options.add");
      const before = await options();
      await add.click();
      await expect.poll(options).toBe(before + 1);
      await expect(forms.block(questions.get("single")!)).toContainText(journeys.form.definition.steps[0]!.blocks[1]!.label[language]);
    });
    await forms.step("page condition", async () => {
      await forms.addQuestion(second, "text");
      await forms.select(forms.builder.locator(`[data-step-id="${second}"]`));
      const condition = "forms-play-inspector.condition.step.root";
      await (await forms.reveal(await forms.panel("inspection"), `${condition}.add`)).click();
      await forms.expand(condition);
      await expect(await forms.reveal(await forms.panel("inspection"), `${condition}.question`)).toBeVisible();
      await expect(await forms.reveal(await forms.panel("inspection"), `${condition}.operator`)).toBeVisible();
    });
    await forms.step("question condition", async () => {
      const id = await forms.addQuestion(second, "number");
      await forms.select(forms.block(id));
      const condition = "forms-play-inspector.condition.question.root";
      await (await forms.reveal(await forms.panel("inspection"), `${condition}.add`)).click();
      await forms.expand(condition);
      await expect(await forms.reveal(await forms.panel("inspection"), `${condition}.question`)).toBeVisible();
    });
    const order = () => forms.ids(forms.blocks, "data-block-id");
    let before: string[] = [];
    await forms.step("reorder", async () => {
      await forms.closePanels();
      before = await order();
      const row = forms.block(before[1]!).locator("[data-bl-focus]").first();
      await row.focus();
      await row.press("Alt+ArrowUp");
      await expect.poll(order).toEqual([before[1], before[0], ...before.slice(2)]);
    });
    await forms.step("delete", async () => {
      before = await order();
      const row = forms.block(before[1]!).locator("[data-bl-focus]").first();
      await row.focus();
      await row.press("Delete");
      await expect.poll(order).toEqual(before.filter((_, index) => index !== 1));
    });
    await forms.step("undo", async () => { await forms.history("undo"); await expect.poll(order).toEqual(before); });
    await forms.step("redo", async () => { await forms.history("redo"); await expect.poll(order).toEqual(before.filter((_, index) => index !== 1)); });
    await forms.step("survives reload", async () => {
      const kept = await order();
      await forms.reload();
      await expect.poll(order).toEqual(kept);
    });
  });

  test("add a welcome page and a minimum length, duplicate a question", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const welcome = localize(journeys.form.definition.welcome, language) as { title: string; text: string };
    await forms.step("open", () => forms.open());
    await forms.step("start without a welcome page", async () => {
      const { welcome: _, ...definition } = form.definition;
      await forms.restore({ ...form, definition: definition as typeof form.definition });
      await expect(forms.node("forms-try.welcome.title")).toHaveCount(0);
    });
    await forms.step("welcome page", async () => {
      await forms.property("forms-play-inspector.form.welcome.title.control", welcome.title);
      await forms.property("forms-play-inspector.form.welcome.text.control", welcome.text);
      await expect(forms.node("forms-try.welcome.title")).toHaveText(welcome.title);
    });
    await forms.step("minimum length", async () => {
      await forms.select(forms.block("name"));
      await forms.property("forms-play-inspector.question.rules.minLength.control", "3");
    });
    await forms.step("too short is refused", async () => {
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", "Al");
      await forms.press("next");
      await expect(forms.answer("name")).toHaveAttribute("aria-invalid", "true");
      await forms.expectStep(form.definition.steps[0]!.title);
    });
    await forms.step("duplicate", async () => {
      await forms.mode("design");
      const count = await forms.blocks.count();
      await forms.select(forms.block("name"));
      await page.keyboard.press("ControlOrMeta+d");
      await expect(forms.blocks).toHaveCount(count + 1);
    });
  });

  test("answer a form with a skipped page and a review page", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [about, animal, finish] = form.definition.steps as [Step, Step, Step];
    const [, pet] = about.blocks;
    const [yes, no] = pet!.options!;
    await forms.step("open", () => forms.open());
    await forms.step("load form", async () => { await forms.restore(form); await forms.mode("fill"); });
    await forms.step("welcome", async () => { await forms.press("start"); await forms.expectStep(about.title); });
    await forms.step("untouched fields are quiet", () => forms.expectQuiet());
    await forms.step("every choice is named by its option", async () => {
      for (const [index, option] of pet!.options!.entries()) await expect.soft(forms.node("forms-try.pet.select").getByRole("radio").nth(index)).toHaveAccessibleName(option.label);
    });
    await forms.step("continue lists what is missing", async () => {
      await forms.press("next");
      await forms.expectStep(about.title);
      const problems = forms.node("forms-try.problems");
      for (const question of about.blocks) await expect(problems).toContainText(question.label);
      await expect(forms.answer("name")).toHaveAttribute("aria-invalid", "true");
    });
    await forms.step("page is shown for one answer", async () => {
      await forms.write("name", "Ada");
      await forms.choice("pet", yes!.label).click();
      await forms.press("next");
      await forms.expectStep(animal.title);
      await forms.press("back");
    });
    await forms.step("page is skipped for the other", async () => {
      await forms.choice("pet", no!.label).click();
      await forms.press("next");
      await forms.expectStep(finish.title);
    });
    await forms.step("review", async () => {
      await forms.choice("stars", "4 ★").click();
      await forms.write("comment", "Kept");
      await forms.press("next");
      await expect(forms.node("forms-try.review")).toHaveText(forms.label("review"));
      await expect(forms.node("forms-try.review.name")).toContainText("Ada");
      await expect(forms.node("forms-try.review.pet")).toContainText(no!.label);
      await expect(forms.node("forms-try.review.pet-name")).toHaveCount(0);
    });
    await forms.step("thank you", async () => {
      await forms.press("submit");
      await expect(forms.node("forms-try.thanks.title")).toHaveText(journeys.form.definition.thanks.title[language]);
    });
    await forms.step("respond again", async () => {
      await forms.press("respond-again");
      await forms.press("start");
      await expect(forms.answer("name")).toHaveValue("");
      await forms.expectQuiet();
    });
    await forms.step("one stored response", async () => expect(await forms.storedResponses()).toHaveLength(1));
  });

  test("read, search, export, discard and restore responses", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language, {}, journeys.responses.length);
    const table = forms.node("forms-responses").getByRole("grid");
    await forms.step("open", () => forms.open());
    await forms.step("load form with responses", async () => { await forms.restore(form); await forms.mode("responses"); });
    await forms.step("summary", async () => {
      for (const question of form.definition.steps[0]!.blocks) await expect(forms.node("forms-responses")).toContainText(question.label);
      await expect.soft(forms.node("forms-responses").getByRole("treeitem").first(), "the summary is visible").toBeVisible({ timeout: 3_000 });
      for (const name of ["summary", "table", "single"]) await forms.expectClickable(forms.node(`forms-responses.view-${name}`));
    });
    await forms.step("table", async () => {
      await forms.view("table");
      await expect(table.locator("[data-table-row-index]")).toHaveCount(journeys.responses.length);
    });
    await forms.step("single response", async () => {
      await forms.view("single");
      await expect(forms.node("forms-responses.position")).toContainText(`1 / ${journeys.responses.length}`);
      await forms.node("forms-responses.next").click();
      await expect(forms.node("forms-responses.position")).toContainText(`2 / ${journeys.responses.length}`);
    });
    await forms.step("search", async () => {
      await forms.view("table");
      await forms.type("forms-responses.search", journeys.expected.search.query);
      await expect(table.locator("[data-table-row-index]")).toHaveCount(journeys.expected.search.matches);
      await forms.type("forms-responses.search", "");
      await expect(table.locator("[data-table-row-index]")).toHaveCount(journeys.responses.length);
    });
    await forms.step("export CSV", async () => {
      const file = await forms.responseFile("csv");
      expect(file.name).toBe(`${form.id}.responses.csv`);
      const [head, ...rows] = parseCsv(file.bytes.toString("utf8")), [expectedHead, ...expectedRows] = journeys.expected.csv[language];
      expect(head).toEqual(expectedHead);
      expect(sorted(rows.map(row => JSON.stringify(row)))).toEqual(sorted(expectedRows.map(row => JSON.stringify(row))));
    });
    await forms.step("export JSON", async () => {
      const stored = await forms.storedResponses();
      expect([...stored].sort((a, b) => a.id.localeCompare(b.id))).toEqual(form.responses);
    });
    await forms.step("discard", async () => {
      await forms.view("single");
      await forms.node("forms-responses.discard").click();
      await expect(forms.node("forms-responses.position")).toContainText(`/ ${journeys.responses.length - 1}`);
    });
    await forms.step("undo discard", async () => {
      await forms.history("undo");
      await expect(forms.node("forms-responses.position")).toContainText(`/ ${journeys.responses.length}`);
    });
  });

  test("back up, start empty, restore and reload", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language, {}, journeys.responses.length);
    let saved: Awaited<ReturnType<Forms["backupFile"]>>;
    const unchanged = async () => {
      const now = (await forms.backupFile()).document;
      expect(now.title).toBe(saved.document.title);
      expect(now.definition).toEqual(saved.document.definition);
      expect([...now.responses].sort((a, b) => a.id.localeCompare(b.id))).toEqual([...saved.document.responses].sort((a, b) => a.id.localeCompare(b.id)));
    };
    await forms.step("open", () => forms.open());
    await forms.step("fill a form", () => forms.restore(form));
    await forms.step("back up", async () => {
      saved = await forms.backupFile();
      expect(saved.name).toMatch(/\.json$/);
      expect(saved.document.responses).toHaveLength(journeys.responses.length);
      expect(saved.document.definition.steps.map(step => step.id)).toEqual(form.definition.steps.map(step => step.id));
    });
    await forms.step("start empty", async () => { await forms.clearSteps(); await forms.expectTotals(0, 0); });
    await forms.step("restore", async () => { await forms.restore(saved.bytes); await forms.expectTotals(3, 5); });
    await forms.step("same as before", unchanged);
    await forms.step("reload", async () => { await forms.reload(); await forms.expectTotals(3, 5); });
    await forms.step("everything still there", unchanged);
  });

  test("load every template", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    await forms.step("open", () => forms.open());
    for (const id of journeys.templates) await forms.step(`template ${id}`, async () => {
      const expected = template(id, language), key = `forms-play-catalogue.template.${id}`;
      const row = await forms.reveal(await forms.panel("catalogue"), key);
      await row.focus();
      await row.press("ArrowRight");
      await (await forms.reveal(await forms.panel("catalogue"), `${key}.use`)).click();
      await forms.expectTotals(expected.definition.steps.length, expected.definition.steps.reduce((sum, step) => sum + step.blocks.length, 0));
      await expect(forms.textbox("forms-play-inspector.title.control")).toHaveValue(expected.title);
      await expect(forms.builder).toContainText(expected.definition.steps[0]!.title);
      await expect(forms.respondent).toContainText(expected.title);
      await forms.uncovered();
    });
  });

  test("answer with the keyboard alone", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [about, , finish] = form.definition.steps as [Step, Step, Step];
    const enter = async (button: string) => { await forms.tabTo(forms.node(`forms-try.${button}`)); await page.keyboard.press("Enter"); };
    await forms.step("open", () => forms.open());
    await forms.step("open and close the documents dialog by keyboard", async () => {
      const opener = forms.builder.getByRole("button", { name: forms.label("addStep"), exact: true }).first();
      await forms.tabTo(opener);
      await page.keyboard.press("ControlOrMeta+o");
      const dialog = page.getByRole("dialog", { name: language === "de" ? "Dokumente auf diesem Gerät" : "Documents on this device" });
      await expect(dialog).toBeVisible();
      await expect(dialog.locator(":focus")).toHaveCount(1);
      await page.keyboard.press("Escape");
      await expect(dialog).toHaveCount(0);
      await expect(opener).toBeFocused();
    });
    await forms.step("load form", async () => { await forms.restore(form); await forms.mode("fill"); });
    await forms.step("start", async () => { await enter("start"); await forms.expectStep(about.title); });
    await forms.step("answer", async () => {
      await forms.tabTo(forms.answer("name"));
      await page.keyboard.type("Ada");
      await forms.settle();
      const radios = forms.node("forms-try.pet.select");
      await forms.tabTo(radios);
      await page.keyboard.press("ArrowRight");
      await page.keyboard.press("Space");
      await expect(radios.getByRole("radio", { checked: true })).toHaveCount(1);
    });
    await forms.step("next", async () => { await enter("next"); await forms.expectStep(finish.title); });
    await forms.step("rate", async () => {
      await forms.tabTo(forms.node("forms-try.stars.select"));
      await page.keyboard.press("Space");
      await enter("next");
    });
    await forms.step("submit", async () => { await enter("submit"); await expect(forms.node("forms-try.thanks.title")).toBeVisible(); });
    await forms.step("design by keyboard", async () => {
      await forms.mode("design");
      const order = () => forms.ids(forms.blocks, "data-block-id"), before = await order();
      const row = forms.block(before[0]!).locator("[data-bl-focus]").first();
      await forms.tabTo(forms.builder.locator('[data-bl-focus][tabindex="0"]'));
      await page.keyboard.press("Home");
      await page.keyboard.press("ArrowDown");
      await expect(row).toBeFocused();
      await page.keyboard.press("Alt+ArrowDown");
      await expect.poll(order).toEqual([before[1], before[0], ...before.slice(2)]);
      await page.keyboard.press("ControlOrMeta+z");
      await expect.poll(order).toEqual(before);
    });
  });

  for (const viewport of journeys.viewports) test(`answer and design on a ${viewport.id}`, async ({ page }, info) => {
    await page.setViewportSize({ width: viewport.width, height: viewport.height });
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const fits = async () => expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
    const desktop = { width: 1440, height: 900 }, size = { width: viewport.width, height: viewport.height };
    await page.setViewportSize(desktop);
    await forms.step("open", () => forms.open());
    await forms.step("design", async () => { await forms.restore(form); await page.setViewportSize(size); await expect(forms.builder).toBeVisible(); await fits(); });
    await forms.step("fill", async () => {
      await page.setViewportSize(desktop);
      await forms.mode("fill");
      await page.setViewportSize(size);
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.node("forms-try.next").scrollIntoViewIfNeeded();
      await expect(forms.node("forms-try.next")).toBeInViewport();
      await fits();
    });
    await forms.step("responses", async () => { await page.setViewportSize(desktop); await forms.mode("responses"); await page.setViewportSize(size); await expect(forms.node("forms-responses")).toBeVisible(); await fits(); });
  });

  for (const colorScheme of ["light", "dark"] as const) test(`accessibility in ${colorScheme}`, async ({ page }, info) => {
    await page.emulateMedia({ colorScheme });
    const forms = new Forms(page, language, info), form = journeyForm(language, {}, journeys.responses.length);
    const audit = () => forms.accessibility(journeys.accessibilityTags);
    await forms.step("open", async () => {
      await forms.open();
      await expect(page.locator("html")).toHaveAttribute("lang", language);
      await expect(page.locator("html")).toHaveAttribute("data-ui-appearance", colorScheme);
    });
    await forms.step("design", async () => { await forms.restore(form); await audit(); });
    await forms.step("welcome", async () => { await forms.mode("fill"); await audit(); });
    await forms.step("page with errors", async () => { await forms.press("start"); await forms.press("next"); await audit(); });
    await forms.step("responses summary", async () => { await forms.mode("responses"); await audit(); });
    await forms.step("responses table", async () => { await forms.view("table"); await audit(); });
  });

  test("a second submit stores nothing more", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const toReview = async () => {
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.choice("pet", form.definition.steps[0]!.blocks[1]!.options![1]!.label).click();
      await forms.press("next");
      await forms.choice("stars", "4 ★").click();
      await forms.press("next");
    };
    await forms.step("open", () => forms.open());
    await forms.step("load form", async () => { await forms.restore(form); await forms.mode("fill"); });
    await forms.step("double click", async () => {
      await toReview();
      await forms.node("forms-try.submit").dblclick();
      await expect(forms.node("forms-try.thanks.title")).toBeVisible();
    });
    await forms.step("stored once", async () => expect(await forms.storedResponses()).toHaveLength(1));
    await forms.step("enter twice", async () => {
      await forms.mode("fill");
      await forms.press("respond-again");
      await toReview();
      const submit = forms.node("forms-try.submit");
      await submit.focus();
      await page.keyboard.press("Enter");
      await page.keyboard.press("Enter");
      await expect(forms.node("forms-try.thanks.title")).toBeVisible();
    });
    await forms.step("stored twice", async () => expect(await forms.storedResponses()).toHaveLength(2));
  });

  test("unfinished answers survive a reload and sent ones do not come back", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [about, animal] = form.definition.steps as [Step, Step];
    await forms.step("open", () => forms.open());
    await forms.step("answer half", async () => {
      await forms.restore(form);
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.choice("pet", about.blocks[1]!.options![0]!.label).click();
      await forms.press("next");
      await forms.write("pet-name", "Momo");
    });
    await forms.step("reload", async () => {
      await forms.reload();
      await forms.mode("fill");
      await forms.expectStep(animal.title);
      await expect(forms.answer("pet-name")).toHaveValue("Momo");
    });
    await forms.step("earlier answers kept", async () => { await forms.press("back"); await expect(forms.answer("name")).toHaveValue("Ada"); });
    await forms.step("nothing was submitted", async () => {
      expect(await forms.storedResponses()).toHaveLength(0);
      await expect(forms.node("forms-responses").getByRole("button", { name: forms.label("fillForm"), exact: true })).toBeVisible();
    });
    await forms.step("submit the kept answers", async () => {
      await forms.mode("fill");
      await forms.press("next");
      await expect(forms.answer("pet-name")).toHaveValue("Momo");
      await forms.press("next");
      await forms.choice("stars", "4 ★").click();
      await forms.press("next");
      await forms.press("submit");
      await expect(forms.node("forms-try.thanks.title")).toBeVisible();
    });
    await forms.step("the next fill starts empty", async () => {
      await forms.reload();
      await forms.mode("fill");
      await expect(forms.node("forms-try.respond-again").or(forms.node("forms-try.start")).first()).toBeVisible();
      if (await forms.node("forms-try.respond-again").isVisible()) await forms.press("respond-again");
      await forms.press("start");
      await expect(forms.answer("name")).toHaveValue("");
      await forms.expectQuiet();
    });
    await forms.step("exactly one response", async () => expect(await forms.storedResponses()).toHaveLength(1));
  });

  test("a closed form takes no answers", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    await forms.step("open", () => forms.open());
    await forms.step("closed", async () => {
      await forms.restore(journeyForm(language, { closed: true }));
      await forms.mode("fill");
      await expect(forms.node("forms-try.closed")).toHaveText(forms.label("closed"));
      for (const button of ["start", "next", "submit"]) await expect(forms.node(`forms-try.${button}`)).toHaveCount(0);
    });
    await forms.step("still closed after reload", async () => { await forms.reload(); await forms.mode("fill"); await expect(forms.node("forms-try.closed")).toBeVisible(); });
  });

  test("a full form takes no further answer", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    await forms.step("open", () => forms.open());
    await forms.step("limit reached", async () => {
      await forms.restore(journeyForm(language, { responseLimit: 1 }, 1));
      await forms.mode("fill");
      await expect(forms.node("forms-try.limit")).toHaveText(forms.label("limit"));
      for (const button of ["start", "next", "submit"]) await expect(forms.node(`forms-try.${button}`)).toHaveCount(0);
    });
    await forms.step("last free place", async () => {
      await forms.mode("design");
      await forms.restore(journeyForm(language, { responseLimit: 2, review: false }, 1));
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.choice("pet", journeyForm(language).definition.steps[0]!.blocks[1]!.options![1]!.label).click();
      await forms.press("next");
      await forms.choice("stars", "4 ★").click();
      await forms.press("submit");
      await expect(forms.node("forms-try.thanks.title")).toBeVisible();
    });
    await forms.step("no further answer offered", async () => {
      await expect(forms.node("forms-try.respond-again")).toHaveCount(0);
      await forms.reload();
      await forms.mode("fill");
      await expect(forms.node("forms-try.submit")).toHaveCount(0);
      await expect(forms.node("forms-try.respond-again")).toHaveCount(0);
    });
  });

  test("two people edit the same form", async ({ page, context }, info) => {
    const author = new Forms(page, language, info), form = journeyForm(language);
    const other = new Forms(await context.newPage(), language, info, author.complaints, "b");
    const [about] = form.definition.steps as [Step];
    const [name, pet] = about.blocks;
    const renamed = { name: `${name!.label} (A)`, pet: `${pet!.label} (B)` };
    const rename = async (who: Forms, question: string, label: string) => {
      await who.select(who.block(question));
      await who.property("forms-play-inspector.question.label.control", label);
    };
    await author.step("first person opens", async () => { await author.open(); await author.restore(form); });
    await other.step("second person sees the form", async () => { await other.open(); await expect(other.block("name")).toContainText(name!.label); });
    await author.step("edits of both arrive", async () => {
      await Promise.all([rename(author, "name", renamed.name), rename(other, "pet", renamed.pet)]);
      for (const who of [author, other]) {
        await expect(who.block("name")).toContainText(renamed.name);
        await expect(who.block("pet")).toContainText(renamed.pet);
      }
    });
    await other.step("second person starts answering", async () => {
      await other.mode("fill");
      await other.press("start");
      await other.write("name", "Grace");
    });
    await author.step("first person rewords the answered question", () => rename(author, "name", name!.label));
    await other.step("respondent is told", async () => {
      await expect(other.node("forms-try.changes")).toContainText(name!.label);
      await expect(other.answer("name")).toHaveValue("Grace");
      await other.node("forms-try.changes.acknowledge").click();
      await expect(other.node("forms-try.changes")).toHaveCount(0);
    });
    await author.step("first person removes the answered question", async () => {
      await author.block("name").getByRole("button", { name: new RegExp(`^${author.label("delete")}:`) }).click();
      await expect(author.block("name")).toHaveCount(0);
    });
    await other.step("respondent is told of the removal", async () => expect(other.node("forms-try.changes")).toContainText(name!.label));
  });

  test("a form with two thousand questions stays responsive", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const scale = JSON.parse(readFileSync(join(repository, journeys.scaleFixture), "utf8"));
    const large = backup("large", "Large", largeForm(scale.form));
    const budgets = journeys.budgets;
    await forms.step("open", () => forms.open());
    await forms.step("load", async () => {
      const started = performance.now();
      await forms.restore(large);
      await forms.expectTotals(scale.expect.form.pages, scale.expect.form.questions);
      const elapsed = performance.now() - started;
      info.annotations.push({ type: "large form open", description: `${elapsed.toFixed(1)} ms` });
      expect(elapsed).toBeLessThan(budgets.openLargeMs);
    });
    await forms.step("scroll the design", async () => {
      const frames = await forms.scrollFrames(forms.builder, 60);
      info.annotations.push({ type: "design frames", description: `p95 ${percentile(frames, 0.95)} ms, longest ${Math.max(...frames)} ms` });
      expect(percentile(frames, 0.95)).toBeLessThan(budgets.frameP95Ms);
      expect(Math.max(...frames)).toBeLessThan(budgets.longestFrameMs);
    });
    await forms.step("type in the form", async () => {
      await forms.mode("fill");
      const box = forms.answer("q-0-1");
      const latencies = await forms.keystrokeLatencies(box, "responsive typing");
      info.annotations.push({ type: "keystrokes", description: `p95 ${percentile(latencies, 0.95)} ms` });
      await expect(box).toHaveValue("responsive typing");
      expect(percentile(latencies, 0.95)).toBeLessThan(budgets.keystrokeP95Ms);
    });
    await forms.step("scroll the page", async () => {
      const frames = await forms.scrollFrames(forms.respondent, 30);
      expect(percentile(frames, 0.95)).toBeLessThan(budgets.frameP95Ms);
    });
  });

  test("an earlier answer is piped into a later title", async ({ page }, info) => {
    const forms = new Forms(page, language, info), piping = journeys.features.piping;
    await forms.step("open", () => forms.open());
    await forms.step("write the title", async () => {
      await forms.restore(journeyForm(language));
      await forms.select(forms.builder.locator('[data-step-id="animal"]'));
      await forms.property("forms-play-inspector.step.title.control", piping.title[language]);
    });
    await forms.step("the answer appears", async () => {
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", piping.answer);
      await forms.choice("pet", journeyForm(language).definition.steps[0]!.blocks[1]!.options![0]!.label).click();
      await forms.press("next");
      await forms.expectStep(piping.shown[language]);
    });
  });

  test("a calculated question", async ({ page }, info) => {
    const forms = new Forms(page, language, info), { factors, values, shown } = journeys.features.calculation;
    let total = "";
    await forms.step("open", () => forms.open());
    await forms.step("author the formula", async () => {
      await forms.restore(calculationForm(language));
      total = await forms.addQuestion("page", "calculated");
      await forms.select(forms.block(total));
      await forms.property("forms-play-inspector.question.expression.control", factors.map(factor => `{${factor.id}}`).join(" * "));
    });
    await forms.step("it computes while answering", async () => {
      await forms.mode("fill");
      for (const [index, factor] of factors.entries()) await forms.write(factor.id, String(values[index]));
      await expect(forms.node(`forms-try.${total}.value`)).toHaveText(shown);
    });
    await forms.step("it is stored", async () => {
      await forms.press("submit");
      const [response] = await forms.storedResponses();
      expect(String(response!.answers.find(answer => answer.questionId === total)?.value)).toBe(shown);
    });
  });

  test("a scored quiz shows right, wrong and the result text", async ({ page }, info) => {
    const forms = new Forms(page, language, info), quiz = journeys.features.quiz, form = quizForm(language);
    const [planet, sides] = form.definition.steps[0]!.blocks;
    const option = (value: string) => planet!.options!.find(entry => entry.value === value)!.label;
    await forms.step("open", () => forms.open());
    await forms.step("show correct answers", async () => {
      await forms.restore(form);
      await (await forms.section("settings", "forms-play-inspector.form.showAnswers.control")).click();
      await expect(forms.node("forms-play-inspector.form.showAnswers.control")).toHaveAttribute("aria-pressed", "true");
    });
    await forms.step("answer", async () => {
      await forms.mode("fill");
      await forms.choice("planet", option(quiz.answers.planet)).click();
      await forms.write("sides", String(quiz.answers.sides));
      await forms.press("submit");
    });
    await forms.step("score and marks", async () => {
      await expect(forms.node("forms-try.score")).toHaveText(forms.label("quizScore").replace("{}", String(quiz.points)).replace("{}", String(quiz.maximum)));
      await expect(forms.respondent).toContainText(form.definition.results ? (form.definition.results as { text: string }[])[quiz.points]!.text : "");
      await expect(forms.respondent).toContainText(forms.label("quizWrong").replace("{label}", planet!.label).replace("{expected}", option("mercury")));
      await expect(forms.respondent).toContainText(`✓ ${sides!.label}: ${forms.label("quizRight")}`);
    });
  });

  test("invalid web addresses are explained before a valid response is submitted", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Webadresse prüfen" : "Check a web address";
    const question = language === "de" ? "Webadresse" : "Web address";
    const confirmation = language === "de" ? "Antwort gespeichert" : "Answer saved";
    const message = language === "de" ? "Geben Sie eine gültige Webadresse ein." : "Enter a valid web address.";
    const malformed = answerValidation.urlHostCases.find(item => item.url === "https://[broken]")!.url;
    const badPort = answerValidation.urlPortCases.find(item => item.url === "https://example.com:70000")!.url;
    const valid = answerValidation.urlHostCases.find(item => item.url === "https://bücher.de/path")!.url;
    const form = backup("url-validation", title, {
      thanks: { title: confirmation },
      steps: [{ id: "page", title, blocks: [{ id: "site", kind: "url", label: question, required: true }] }],
    });
    await forms.step("open", () => forms.open());
    await forms.step("load a URL question", async () => { await forms.restore(form); await forms.mode("fill"); });
    for (const invalid of [malformed, badPort]) await forms.step("explain an invalid address", async () => {
      await forms.write("site", invalid);
      await forms.press("submit");
      await expect(forms.answer("site")).toHaveAttribute("aria-invalid", "true");
      await expect(forms.respondent.getByText(message, { exact: true }).first()).toBeVisible();
      await expect(forms.node("forms-try.thanks.title")).toHaveCount(0);
    });
    await forms.step("submit a valid address", async () => {
      await forms.write("site", valid);
      await forms.press("submit");
      await expect(forms.node("forms-try.thanks.title")).toHaveText(confirmation);
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      expect(responses[0]!.answers.find(answer => answer.questionId === "site")?.value).toBe(valid);
    });
  });

  test("typed and cleared numeric answers stay exact through scoring, Results, and export", async ({ page }, info) => {
    const forms = new Forms(page, language, info), precision = journeys.features.precision;
    const title = precision.title[language];
    const optionalLabel = precision.optional[language];
    const form = backup("wide-number", title, {
      steps: [{ id: "numbers", title, blocks: [
        { id: "wide", kind: "number", label: precision.question[language], required: true, score: { points: 1, correct: precision.correct } },
        { id: "estimate", kind: "number", label: optionalLabel, score: { points: 2, correct: null } },
      ] }],
    });
    const spinbutton = (id: string) => {
      const field = forms.node(`forms-try.${id}.input`);
      return field.and(page.getByRole("spinbutton")).or(field.getByRole("spinbutton")).first();
    };
    await forms.step("open", () => forms.open());
    await forms.step("enter the neighboring integer and clear the optional estimate", async () => {
      await forms.restore(form);
      await forms.mode("fill");
      const wide = spinbutton("wide"), estimate = spinbutton("estimate");
      await wide.fill(precision.entered);
      await wide.press("Tab");
      await expect(wide).toHaveValue(precision.entered);
      await estimate.fill("42");
      await estimate.press("Tab");
      await expect(estimate).toHaveValue("42");
      await estimate.clear();
      await estimate.press("Tab");
      await expect(estimate).toHaveValue("");
      await forms.press("submit");
      await expect(forms.node("forms-try.score")).toHaveText(forms.label("quizScore").replace("{}", "0").replace("{}", "1"));
    });
    await forms.step("read and export the exact integer", async () => {
      await forms.mode("responses");
      await forms.view("single");
      await expect(forms.node("forms-responses").getByText(precision.entered, { exact: true })).toBeVisible();
      const { bytes } = await forms.responseFile("csv");
      const [columns, ...rows] = parseCsv(bytes.toString("utf8"));
      const exactColumn = columns!.indexOf(precision.question[language]), emptyColumn = columns!.indexOf(optionalLabel);
      expect(exactColumn).toBeGreaterThanOrEqual(0);
      expect(emptyColumn).toBeGreaterThanOrEqual(0);
      expect(rows.map(row => [row[exactColumn], row[emptyColumn]])).toEqual([[precision.entered, ""]]);
    });
  });

  test("removing the keyed choice in the editor leaves the question unscored", async ({ page }, info) => {
    const forms = new Forms(page, language, info), quiz = journeys.features.quiz, form = quizForm(language);
    const [planet, sides] = form.definition.steps[0]!.blocks;
    const remaining = planet!.options!.filter(option => option.value !== "mercury");
    const choice = remaining.find(option => option.value === quiz.answers.planet)!;
    await forms.step("open", () => forms.open());
    await forms.step("remove the keyed option from the batch editor", async () => {
      await forms.restore(form);
      await forms.select(forms.block(planet!.id));
      await forms.property("forms-play-inspector.question.optionLines.control", remaining.map(option => option.label).join("\n"));
    });
    await forms.step("score only the question with a remaining answer key", async () => {
      await forms.mode("fill");
      await expect(forms.node("forms-try.planet.select").getByRole("radio")).toHaveCount(remaining.length);
      await forms.choice(planet!.id, choice.label).click();
      await forms.write(sides!.id, String(quiz.answers.sides));
      await forms.press("submit");
      await expect(forms.node("forms-try.score")).toHaveText(forms.label("quizScore").replace("{}", String(quiz.points)).replace("{}", String(quiz.points)));
    });
  });

  test("each form has its own theme with a readable accent", async ({ page }, info) => {
    const forms = new Forms(page, language, info), { accent } = journeys.features.theme;
    const applied = () => forms.respondent.evaluate(form => ({ accent: (form as HTMLElement).style.getPropertyValue("--color-primary"), scheme: form.getAttribute("data-ui-theme") }));
    await forms.step("open", () => forms.open());
    await forms.step("choose an accent", async () => {
      await forms.restore(journeyForm(language));
      await forms.section("appearance", "forms-play-inspector.form.theme.accent.control");
      await forms.property("forms-play-inspector.form.theme.accent.control", accent);
      await expect(forms.node("forms-play-inspector.form.theme.contrast")).toBeVisible();
      const readable = themeAccent(accent, THEME_BACKGROUNDS.light).accent;
      await expect.poll(async () => (await applied()).accent).toBe(readable);
      expect(themeContrast(readable, THEME_BACKGROUNDS.light)).toBeGreaterThanOrEqual(3);
    });
    await forms.step("dark form in a light app", async () => {
      await forms.choose(await forms.section("appearance", "forms-play-inspector.form.theme.scheme.control"), forms.label("dark"));
      await expect.poll(applied).toEqual({ accent: themeAccent(accent, THEME_BACKGROUNDS.dark).accent, scheme: "dark" });
      await forms.accessibility(journeys.accessibilityTags);
    });
    await forms.step("another form has none", async () => {
      await forms.restore(journeyForm(language));
      await expect.poll(applied).toEqual({ accent: "", scheme: null });
    });
  });

  test("a copied link opens in a fresh browser straight into filling, prefilled", async ({ page, browser, baseURL }, info) => {
    const author = new Forms(page, language, info), form = journeyForm(language), { prefill } = journeys.features;
    let link = "";
    await author.step("open", () => author.open());
    await author.step("copy link", async () => { await author.restore(form); link = await author.copyLink(); });
    const context = await browser.newContext({ locale, baseURL, viewport: { width: 1440, height: 900 } });
    const guest = new Forms(await context.newPage(), language, info, author.complaints, "b");
    await guest.step("refuse a malformed shared document", async () => {
      const current = new URL(link);
      const invalid = await writeLaunchLink({ origin: current.origin, pathname: current.pathname, search: current.search, hash: current.hash }, { payload: "{", mode: "fill" });
      if (invalid.kind !== "link") throw Error("The malformed document fixture needs a valid outer link");
      await guest.expectInputRefusal("openSharedLink", "dispatch-failed", async () => {
        await guest.open(invalid.url);
        const refusal = language === "de" ? "Das Dokument konnte nicht geöffnet werden. Öffnen Sie den Link erneut." : "The document could not be opened. Try opening the link again.";
        await expect(guest.page.locator("[data-semio-transient-notice]").filter({ hasText: refusal })).toBeVisible();
        await expect(guest.page.locator(`[id="${journeys.modes.fill}"]`).first()).not.toHaveAttribute("aria-pressed", "true");
      });
    });
    await guest.step("open the link", async () => {
      await guest.open(`${link}&p.name=${encodeURIComponent(prefill)}`);
      await expect(guest.node("forms-try.title")).toHaveText(form.title);
      await expect(guest.page.locator(`[id="${journeys.modes.fill}"]`).first()).toHaveAttribute("aria-pressed", "true");
    });
    await guest.step("prefilled", async () => { await guest.press("start"); await expect(guest.answer("name")).toHaveValue(prefill); });
    await context.close();
  });

  test("an answer file is downloaded and imported twice without duplicates", async ({ page, browser, baseURL }, info) => {
    const author = new Forms(page, language, info), form = journeyForm(language);
    let link = "", file: Buffer = Buffer.alloc(0);
    await author.step("open", () => author.open());
    await author.step("share", async () => { await author.restore(form); link = await author.copyLink(); });
    const context = await browser.newContext({ locale, baseURL, viewport: { width: 1440, height: 900 } });
    const guest = new Forms(await context.newPage(), language, info, author.complaints, "b");
    await guest.step("answer", async () => {
      await guest.open(link);
      await expect(guest.node("forms-try.title")).toHaveText(form.title);
      await answerWithoutPet(guest);
    });
    await guest.step("download the answer file", async () => {
      const download = await guest.download(guest.respondent.getByRole("button", { name: guest.label("downloadAnswers"), exact: true }));
      expect(download.name).toMatch(/\.answers\.json$/);
      file = download.bytes;
      const content = JSON.parse(file.toString("utf8")) as { schema: string; responses: unknown[] };
      expect([content.schema, content.responses.length]).toEqual(["forms.answers", 1]);
    });
    await context.close();
    const notices = page.locator("[data-semio-transient-notice]");
    await author.step("import", async () => {
      await author.importAnswers(file);
      await expect(notices.filter({ hasText: tableImportFeedback.complete[language] })).toBeVisible();
      expect(await author.storedResponses()).toHaveLength(1);
    });
    await author.step("import again", async () => {
      await author.importAnswers(file);
      await expect(notices.filter({ hasText: tableImportFeedback.unchanged[language] })).toBeVisible();
      expect(await author.storedResponses()).toHaveLength(1);
    });
    await author.step("import an older answer and sort by submission time", async () => {
      const [, older] = journeyForm(language, {}, 2).responses;
      const olderName = older!.answers.find(answer => answer.questionId === "name")!.value as string;
      const earlier = Buffer.from(JSON.stringify({ schema: "forms.answers", responses: [older] }));
      await author.importAnswers(earlier);
      await author.view("table");
      const rows = author.node("forms-responses").getByRole("grid").locator("[data-table-row-index]");
      await expect(rows).toHaveCount(2);
      await expect(rows.last()).toContainText(olderName);
      const direction = author.node("forms-responses.direction");
      await direction.focus();
      await direction.press("Enter");
      await expect(rows.first()).toContainText(olderName);
    });
  });

  test("copy, cut, paste, duplicate, delete and reorder by keyboard, each undone", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [name] = form.definition.steps[0]!.blocks;
    const order = () => forms.ids(forms.blocks, "data-block-id");
    let start: string[] = [];
    const undone = async () => { await forms.history("undo"); await expect.poll(order).toEqual(start); };
    const on = async (id: string, keys: string) => { await forms.select(forms.block(id)); await page.keyboard.press(keys); };
    const copied = () => expect.poll(() => forms.clipboard()).toContain(name!.label);
    await forms.step("open", () => forms.open());
    await forms.step("load", async () => { await forms.restore(form); await forms.clearClipboard(); start = await order(); });
    await forms.step("duplicate", async () => { await on("name", "ControlOrMeta+d"); await expect(forms.blocks).toHaveCount(start.length + 1); await undone(); });
    await forms.step("reorder", async () => { await on("name", "Alt+ArrowDown"); await expect.poll(order).toEqual([start[1], start[0], ...start.slice(2)]); await undone(); });
    await forms.step("delete", async () => { await on("name", "Delete"); await expect.poll(order).toEqual(start.slice(1)); await undone(); });
    await forms.step("copy and paste", async () => {
      await on("name", "ControlOrMeta+c");
      await copied();
      await on("stars", "ControlOrMeta+v");
      await expect(forms.blocks).toHaveCount(start.length + 1);
      await expect(forms.blocks.nth(start.indexOf("stars") + 1)).toContainText(name!.label);
      await undone();
    });
    await forms.step("cut and paste", async () => {
      await forms.clearClipboard();
      await on("name", "ControlOrMeta+x");
      await expect.poll(order).toEqual(start.slice(1));
      await copied();
      await on("stars", "ControlOrMeta+v");
      await expect(forms.blocks).toHaveCount(start.length);
      await expect(forms.blocks.nth(start.indexOf("stars"))).toContainText(name!.label);
      await forms.history("undo");
      await undone();
    });
  });

  test("a page condition authored in the builder branches", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [about, animal, finish] = form.definition.steps as [Step, Step, Step];
    const pet = about.blocks[1]!, [yes, no] = pet.options!;
    const rule = "forms-play-inspector.condition.step.root";
    await forms.step("open", () => forms.open());
    await forms.step("load without the condition", async () => {
      const { condition: _, ...open } = animal as Step & { condition?: unknown };
      await forms.restore({ ...form, definition: { ...form.definition, steps: [about, open, finish] } });
    });
    await forms.step("author the condition", async () => {
      await forms.select(forms.builder.locator(`[data-step-id="${animal.id}"]`));
      const panel = await forms.panel("inspection");
      await (await forms.reveal(panel, `${rule}.add`)).click();
      await forms.expand(rule);
      for (const [part, option] of [["question", pet.label], ["operator", forms.label("is")], ["value", yes!.label]] as const) {
        await forms.reveal(panel, `${rule}.${part}.control`);
        await forms.choose(forms.node(`${rule}.${part}.control`), option);
      }
    });
    await forms.step("the page is shown", async () => {
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.choice("pet", yes!.label).click();
      await forms.press("next");
      await forms.expectStep(animal.title);
      await forms.press("back");
    });
    await forms.step("the page is skipped", async () => {
      await forms.choice("pet", no!.label).click();
      await forms.press("next");
      await forms.expectStep(finish.title);
    });
  });

  test("response charts and the readable answers of every kind", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language, {}, journeys.responses.length);
    const results = forms.node("forms-responses");
    const keyed = (key: string) => results.locator(`[data-ui-node-key="${key}"]`);
    await forms.step("open", () => forms.open());
    await forms.step("charts", async () => {
      await forms.restore(form);
      await forms.mode("responses");
      const words = { yes: forms.label("yes"), no: forms.label("no"), signature: forms.label("signature"), dayFirst: language === "de" };
      const report = responseReport(form.definition, form.responses, { search: "", sort: "", descending: true }, words);
      for (const question of report.questions) for (const [index, bar] of question.bars.entries()) {
        const chart = await forms.scrollTo(results, keyed(`${question.id}.${index + (question.number ? 1 : 0)}.bar`));
        await expect(chart).toHaveRole("progressbar");
        await expect(chart).toHaveAttribute("aria-valuenow", String(bar.count));
        await expect(results).toContainText(`${bar.label}: ${bar.count} (${Math.round((bar.count * 100) / question.answered)} %)`);
      }
      await expect(results).toContainText(forms.label("average"));
    });
    await forms.step("every kind", async () => {
      await forms.mode("design");
      await forms.restore(everyKindForm(language));
      await forms.mode("responses");
      await forms.view("single");
      for (const { question, shown } of journeys.features.everyKind) {
        const row = await forms.scrollTo(results, keyed(question.id));
        await expect(row).toContainText(question.label[language]);
        await expect(row).toContainText(shown[language]);
      }
    });
  });

  test("answer and clear rows on a wide matrix", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Breite Matrix" : "Wide matrix";
    const column = (index: number) => ({ value: `c${index}`, label: `${language === "de" ? "Auswahl" : "Choice"} ${index}` });
    const options = Array.from({ length: matrixColumns.columnCount }, (_, index) => column(index + 1));
    const rows = [{ value: "first", label: language === "de" ? "Erste Zeile" : "First row" }, { value: "second", label: language === "de" ? "Zweite Zeile" : "Second row" }];
    const [first, middle, last] = matrixColumns.cases;
    const control = (row: string) => forms.node(`forms-try.matrix.${row}.select`);
    const next = forms.node("forms-try.matrix.columns.later");
    const previous = forms.node("forms-try.matrix.columns.earlier");
    const clear = forms.node("forms-try.matrix.first.clear");
    await forms.step("open", () => forms.open());
    await forms.step("load the matrix", async () => {
      await forms.restore(backup("wide-matrix", title, { steps: [{ id: "page", title, blocks: [{ id: "matrix", kind: "matrix", label: title, rows, options, default: { first: column(first!.chosen).value } }] }] }));
      await forms.mode("fill");
      await expect(control("first")).toContainText(column(first!.chosen).label);
    });
    await forms.step("reach later columns by keyboard", async () => {
      await next.focus();
      await next.press("Enter");
      await expect(forms.node("forms-try.matrix.columns.range")).toContainText(`${middle!.first}–${middle!.last}`);
      await next.press("Enter");
      await expect(forms.node("forms-try.matrix.columns.range")).toContainText(`${last!.first}–${last!.last}`);
      await forms.choose(control("second"), column(last!.last - 1).label);
      await expect(control("second")).toContainText(column(last!.last - 1).label);
    });
    await forms.step("clear just one row", async () => {
      await clear.press("Enter");
      await expect(clear).toHaveCount(0);
      await expect(control("second")).toContainText(column(last!.last - 1).label);
      await previous.press("Enter");
      await expect(control("second")).toContainText(column(last!.last - 1).label);
    });
    await forms.step("browse a middle column page on a phone", async () => {
      await page.setViewportSize({ width: 320, height: 900 });
      await expect(previous).toBeVisible();
      await expect(next).toBeVisible();
      await expect(control("second")).toContainText(column(last!.last - 1).label);
      await expect.poll(() => forms.respondent.evaluate(element => element.scrollWidth - element.clientWidth)).toBeLessThanOrEqual(1);
    });
  });

  test("page and submit image choices with long sources", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Bilder auswählen" : "Choose images";
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><!--${"x".repeat(420)}--><rect width="8" height="8" fill="blue"/></svg>`;
    const src = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;
    const options = Array.from({ length: 30 }, (_, index) => ({ value: `choice-${index + 1}`, label: `${language === "de" ? "Bild" : "Image"} ${index + 1}`, src }));
    const toggles = () => forms.scope.locator('[data-ui-node-key^="forms-try.gallery.choice-"][data-ui-node-key$=".toggle"]');
    const image = (value: string) => {
      const node = forms.node(`forms-try.gallery.${value}.image`);
      return node.and(page.locator("img")).or(node.locator("img")).first();
    };
    let firstPage: string[] = [], selected = "";
    await forms.step("open", () => forms.open());
    await forms.step("load the image choices", async () => {
      expect(Buffer.byteLength(src)).toBeGreaterThan(512);
      await forms.restore(backup("long-image-choices", title, { settings: { review: true }, steps: [{ id: "page", title, blocks: [{ id: "gallery", kind: "multi", appearance: "images", label: title, options }] }] }));
      await forms.mode("fill");
      await expect(forms.node("forms-try.gallery.choice-1.toggle")).toBeVisible();
      await expect(image("choice-1")).toBeVisible();
      await expect.poll(() => image("choice-1").evaluate((element: HTMLImageElement) => element.complete && element.naturalWidth > 0)).toBe(true);
      firstPage = await toggles().evaluateAll(nodes => nodes.map(node => node.getAttribute("data-ui-node-key")!));
      expect(firstPage.length).toBeGreaterThan(0);
      expect(firstPage.length).toBeLessThan(options.length);
    });
    await forms.step("select a later image", async () => {
      await forms.node("forms-try.gallery.later").click();
      await expect.poll(async () => (await toggles().first().getAttribute("data-ui-node-key")) ?? "").not.toBe(firstPage[0]);
      const key = (await toggles().first().getAttribute("data-ui-node-key"))!;
      expect(firstPage).not.toContain(key);
      selected = key.slice("forms-try.gallery.".length, -".toggle".length);
      await expect(image(selected)).toBeVisible();
      await toggles().first().click();
      await forms.press("next");
    });
    await forms.step("submit the selected image", async () => {
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      expect(responses[0]?.answers.find(answer => answer.questionId === "gallery")?.value).toEqual([selected]);
    });
  });

  test("load and revisit an image choice spanning resource pages", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Bild aus mehreren Seiten" : "Image across resource pages";
    const option = language === "de" ? "Blaues Quadrat" : "Blue square";
    const nextTitle = language === "de" ? "Bestätigung" : "Confirmation";
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><!--${"x".repeat(1_650_000)}--><rect width="8" height="8" fill="blue"/></svg>`;
    const src = `data:image/svg+xml;base64,${Buffer.from(svg).toString("base64")}`;
    const node = forms.node("forms-try.gallery.blue.image");
    const image = node.and(page.locator("img")).or(node.locator("img")).first();
    const toggle = forms.node("forms-try.gallery.blue.toggle");
    const decoded = () => expect.poll(() => image.evaluate((element: HTMLImageElement) => [element.naturalWidth, element.naturalHeight]), { timeout: 60_000 }).toEqual([8, 8]);
    await forms.step("open", () => forms.open());
    await forms.step("load and decode a paged image", async () => {
      expect(Buffer.byteLength(src)).toBeGreaterThan(2_200_000);
      await forms.restore(backup("paged-image-choice", title, { steps: [
        { id: "gallery-page", title, blocks: [{ id: "gallery", kind: "multi", appearance: "images", label: title, options: [{ value: "blue", label: option, src }] }] },
        { id: "confirmation-page", title: nextTitle, blocks: [{ id: "comment", kind: "text", label: nextTitle }] },
      ] }));
      await forms.mode("fill");
      await expect(toggle).toBeVisible();
      await decoded();
      await toggle.click();
    });
    await forms.step("leave and revisit the image", async () => {
      await forms.press("next");
      await expect(forms.answer("comment")).toBeVisible();
      await expect(node).toHaveCount(0);
      await forms.press("back");
      await decoded();
    });
    await forms.step("submit the retained selection", async () => {
      await forms.press("next");
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      expect(responses[0]?.answers.find(answer => answer.questionId === "gallery")?.value).toEqual(["blue"]);
    });
  });

  test("answer an image choice when its preview exceeds the display budget", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Große Bildauswahl" : "Large image choice";
    const option = language === "de" ? "Blaues Quadrat" : "Blue square";
    const { prefix, suffix, oversized } = windowImage;
    const src = prefix + "x".repeat(oversized.repeat) + suffix;
    const preview = forms.node("forms-try.gallery.blue.image");
    await forms.step("open", () => forms.open());
    await forms.step("show the unavailable preview and keep the choice usable", async () => {
      await forms.restore(backup("oversized-image-choice", title, { steps: [
        { id: "gallery-page", title, blocks: [{ id: "gallery", kind: "multi", appearance: "images", label: title, options: [{ value: "blue", label: option, src }] }] },
      ] }));
      await forms.mode("fill");
      await expect(preview).toContainText(oversized[language]);
      await expect(preview).toContainText(option);
      await forms.node("forms-try.gallery.blue.toggle").click();
    });
    await forms.step("submit the choice with an unavailable preview", async () => {
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      expect(responses[0]?.answers.find(answer => answer.questionId === "gallery")?.value).toEqual(["blue"]);
    });
    await forms.step("remove the oversized source in the inspector", async () => {
      await forms.mode("design");
      await forms.select(forms.block("gallery"));
      const inspector = await forms.panel("inspection");
      const sourceKey = "forms-play-inspector.option.blue.src";
      const present = await forms.reveal(inspector, sourceKey + ".present");
      await expect(present).toContainText(language === "de" ? "Bildquelle ist festgelegt" : "Image source is set");
      const remove = await forms.reveal(inspector, sourceKey + ".remove");
      await expect(remove).toHaveAccessibleName(language === "de" ? "Bild entfernen" : "Remove image");
      await remove.click();
      await expect(forms.node(sourceKey + ".present")).toHaveCount(0);
      await forms.mode("fill");
      if (await forms.node("forms-try.respond-again").isVisible()) await forms.press("respond-again");
      await expect(forms.node("forms-try.gallery.blue.toggle")).toBeVisible();
      await expect(preview).toHaveCount(0);
    });
  });

  test("page a long multi-choice search and submit every selection", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const { selectedCount } = choiceSearch;
    const { title: titles, optionPrefix, group, groupCount, additional } = journeys.features.expandedMultiChoice;
    const title = titles[language];
    const grouped = `${optionPrefix[language]} ${group[language]}`;
    const defaults = Array.from({ length: selectedCount }, (_, index) => ({
      value: `topic-${index + 1}`,
      label: `${index < groupCount ? grouped : optionPrefix[language]} ${index + 1}`,
    }));
    const selected = defaults.map(option => option.value);
    const extra = { value: "conservation", label: `${optionPrefix[language]} — ${additional[language]}` };
    const toggle = forms.node(`forms-try.topics.${extra.value}.toggle`);
    const earlier = forms.node("forms-try.topics.earlier"), later = forms.node("forms-try.topics.later");
    const file = backup("expanded-multi-choice", title, {
      settings: { review: true },
      steps: [{ id: "page", title, blocks: [{ id: "topics", kind: "multi", label: title, options: [...defaults, extra], default: selected }] }],
    });
    await forms.step("open", () => forms.open());
    await forms.step("load an answer at the display limit", async () => {
      await forms.restore(file);
      await forms.mode("fill");
      await expect(forms.textbox("forms-try.topics.filter")).toBeVisible();
      await expect(toggle).toHaveCount(0);
    });
    await forms.step("page through matching choices by keyboard", async () => {
      await forms.type("forms-try.topics.filter", optionPrefix[language]);
      await expect(toggle).toHaveCount(0);
      await later.focus();
      await later.press("Enter");
      await expect(toggle).toBeVisible();
      await toggle.click();
      await expect(earlier).toBeVisible();
    });
    await forms.step("narrow the search while on a later page", async () => {
      await forms.type("forms-try.topics.filter", grouped);
      await expect(forms.node("forms-try.topics.topic-1.toggle")).toBeVisible();
      await expect(earlier).toHaveCount(0);
      await expect(later).toBeVisible();
      await forms.type("forms-try.topics.filter", extra.label);
      await expect(toggle).toBeVisible();
      await expect(earlier).toHaveCount(0);
      await forms.press("next");
      await expect(forms.respondent).toContainText(extra.label);
    });
    await forms.step("submit all selected options", async () => {
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      const values = responses[0]?.answers.find(answer => answer.questionId === "topics")?.value;
      expect(values).toHaveLength(selectedCount + 1);
      expect(values).toEqual(expect.arrayContaining([...selected, extra.value]));
    });
  });

  test("submit distinct imported choices with matching long prefixes", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Importierte Auswahl" : "Imported choices";
    const option = (item: string, label: string) => ({
      value: choiceReferences.cases.find(entry => entry.label === item)!.value,
      label,
    });
    const first = option("ascii-long-a", language === "de" ? "Blau" : "Blue");
    const second = option("ascii-long-b", language === "de" ? "Grün" : "Green");
    const options = [first, second];
    const menu = forms.node("forms-try.color.select");
    const check = (name: string) => forms.respondent.getByRole("checkbox", { name, exact: true });

    await forms.step("open", () => forms.open());
    await forms.step("load the imported choices", async () => {
      await forms.restore(backup("long-choice-values", title, { steps: [{ id: "page", title, blocks: [
        { id: "color", kind: "single", label: language === "de" ? "Eine Farbe" : "One color", options },
        { id: "colors", kind: "multi", label: language === "de" ? "Mehrere Farben" : "Several colors", options },
      ] }] }));
      await forms.mode("fill");
    });
    await forms.step("choose one menu item and select both checkboxes by keyboard", async () => {
      await forms.choose(menu, second.label);
      await expect(menu).toContainText(second.label);
      for (const { label } of options) {
        await check(label).focus();
        await check(label).press("Space");
        await expect(check(label)).toBeChecked();
      }
    });
    await forms.step("submit the exact values", async () => {
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      const answers = responses[0]!.answers;
      expect(answers.find(answer => answer.questionId === "color")?.value).toBe(second.value);
      expect(answers.find(answer => answer.questionId === "colors")?.value).toEqual([first.value, second.value]);
    });
  });

  test("answer and reopen imported question IDs containing a hash", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Importierte Fragen" : "Imported questions";
    const search = language === "de" ? "Fischotter" : "River otter";
    const firstAnswer = language === "de" ? "Am Fluss" : "By the river";
    const secondAnswer = language === "de" ? "Heute" : "Today";
    const confirmation = language === "de" ? "Antwort gespeichert" : "Answer saved";
    const options = Array.from({ length: 32 }, (_, index) => ({ value: `choice-${index}`, label: `${language === "de" ? "Tier" : "Animal"} ${index + 1}` }));
    options.push({ value: "otter", label: search });
    const select = forms.node("forms-try.pet.select");
    const backupFile = backup("imported-ids", title, {
      settings: { review: true },
      thanks: { title: confirmation },
      steps: [{ id: "page", title, blocks: [
        { id: "pet", kind: "single", label: language === "de" ? "Tiere" : "Animals", options },
        { id: "pet#filter", kind: "text", label: language === "de" ? "Ort" : "Place", required: true },
        { id: "a#b", kind: "text", label: language === "de" ? "Zeit" : "Time", required: true },
      ] }],
    });
    await forms.step("open", () => forms.open());
    await forms.step("load IDs supplied by an import", async () => {
      await forms.restore(backupFile);
      await forms.mode("fill");
      await expect(forms.answer("pet#filter")).toBeVisible();
    });
    await forms.step("keep the filter and the two answers separate", async () => {
      await forms.write("pet#filter", firstAnswer);
      await forms.write("a#b", secondAnswer);
      await forms.type("forms-try.pet.filter", search);
      await forms.choose(select, search);
      await expect(forms.answer("pet#filter")).toHaveValue(firstAnswer);
      await expect(forms.answer("a#b")).toHaveValue(secondAnswer);
    });
    await forms.step("reopen the entered answers", async () => {
      await forms.reload();
      if (!(await forms.respondent.isVisible())) await forms.mode("fill");
      await expect(select).toContainText(search);
      await expect(forms.answer("pet#filter")).toHaveValue(firstAnswer);
      await expect(forms.answer("a#b")).toHaveValue(secondAnswer);
    });
    await forms.step("review and submit", async () => {
      await forms.press("next");
      await expect(forms.respondent).toContainText(firstAnswer);
      await expect(forms.respondent).toContainText(secondAnswer);
      await forms.press("submit");
      await expect(forms.node("forms-try.thanks.title")).toHaveText(confirmation);
    });
  });

  test("sign by pointer and by keyboard", async ({ page }, info) => {
    const forms = new Forms(page, language, info), { question, typed } = journeys.features.signature;
    const pad = () => forms.respondent.getByRole("group", { name: question[language], exact: true });
    const status = () => pad().getByRole("status");
    await forms.step("open", () => forms.open());
    await forms.step("load", async () => { await forms.restore(signatureForm(language)); await forms.mode("fill"); await expect(status()).toHaveText(forms.label("unsigned")); });
    await forms.step("draw", async () => {
      const surface = pad().getByRole("img");
      await surface.scrollIntoViewIfNeeded();
      const box = (await surface.boundingBox())!;
      await page.mouse.move(box.x + box.width * 0.2, box.y + box.height * 0.5);
      await page.mouse.down();
      for (const [x, y] of [[0.35, 0.2], [0.5, 0.8], [0.7, 0.4]] as const) await page.mouse.move(box.x + box.width * x, box.y + box.height * y, { steps: 8 });
      await page.mouse.up();
      await expect(status()).toHaveText(new RegExp(`^${forms.label("signed")}, 1 `));
    });
    await forms.step("clear", async () => {
      await pad().getByRole("button", { name: forms.label("signatureClear"), exact: true }).click();
      await expect(status()).toHaveText(forms.label("unsigned"));
    });
    await forms.step("sign by keyboard", async () => {
      await forms.tabTo(pad().getByRole("textbox", { name: forms.label("signatureName") }));
      await page.keyboard.type(typed);
      await page.keyboard.press("Enter");
      await expect(status()).toHaveText(new RegExp(`^${forms.label("signed")}, \\d+ `));
    });
    await forms.step("submit by keyboard", async () => {
      await forms.tabTo(forms.node("forms-try.submit"));
      await page.keyboard.press("Enter");
      await expect(forms.node("forms-try.respond-again")).toBeVisible();
      const [response] = await forms.storedResponses();
      expect((response!.answers[0]!.value as { strokes: unknown[] }).strokes.length).toBeGreaterThan(0);
    });
  });

  for (const phone of journeys.features.phones) test(`answer on a phone ${phone.width} px wide`, async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const touchable = () => forms.expectTouchable(journeys.features.targetPx);
    await forms.step("open", () => forms.open());
    await forms.step("welcome", async () => { await forms.restore(form); await forms.mode("fill"); await page.setViewportSize(phone); await touchable(); });
    await forms.step("first page with problems", async () => { await forms.press("start"); await forms.press("next"); await touchable(); });
    await forms.step("last page", async () => {
      await forms.write("name", "Ada");
      await forms.choice("pet", form.definition.steps[0]!.blocks[1]!.options![1]!.label).click();
      await forms.press("next");
      await forms.choice("stars", "4 ★").click();
      await touchable();
      await expect(forms.node("forms-try.next")).toBeInViewport();
    });
    await forms.step("review", async () => { await forms.press("next"); await touchable(); });
    await forms.step("thank you", async () => { await forms.press("submit"); await expect(forms.node("forms-try.thanks.title")).toBeVisible(); await touchable(); });
  });

  test("building and answering stay on the page's own origin and edits survive successive reloads", async ({ page, context }, info) => {
    const forms = new Forms(page, language, info), requested: string[] = [];
    context.on("request", request => requested.push(request.url()));
    page.on("websocket", socket => requested.push(socket.url()));
    const title = journeys.features.calculation.title[language];
    let question = "", before = 0;
    await forms.step("open", () => forms.open());
    await forms.step("build", async () => {
      await forms.clearSteps();
      await forms.property("forms-play-inspector.title.control", title);
      question = await forms.addQuestion(await forms.addStep(), "text");
    });
    await forms.step("answer", async () => {
      before = (await forms.storedResponses()).length;
      await forms.mode("fill");
      await expect(forms.node("forms-try.start").or(forms.answer(question)).first()).toBeVisible();
      if (await forms.node("forms-try.start").count()) await forms.press("start");
      await forms.write(question, "Ada");
      for (let turn = 0; turn < 3 && !(await forms.node("forms-try.submit").isVisible()); turn++) await forms.press("next");
      await forms.press("submit");
      expect(await forms.storedResponses()).toHaveLength(before + 1);
    });
    await forms.step("reload", async () => {
      await forms.reload();
      await forms.mode("design");
      await forms.expectTotals(1, 1);
      await expect(forms.textbox("forms-play-inspector.title.control")).toHaveValue(title);
      expect(await forms.storedResponses()).toHaveLength(before + 1);
    });
    await forms.step("edit after returning", async () => {
      await forms.addStep();
      await forms.expectTotals(2, 1);
      await expect(forms.scope.locator("[data-semio-unsaved-marker]")).toHaveCount(0);
    });
    await forms.step("reload the new edit", async () => {
      await forms.reload();
      await forms.mode("design");
      await forms.expectTotals(2, 1);
      await expect(forms.textbox("forms-play-inspector.title.control")).toHaveValue(title);
      expect(await forms.storedResponses()).toHaveLength(before + 1);
    });
    const own = new URL(page.url()).host;
    expect(requested.filter(url => /^(https?|wss?):/.test(url) && new URL(url).host !== own)).toEqual([]);
  });

  test("move choices and matrix rows by keyboard, stopped at the ends and undone", async ({ page }, info) => {
    await page.setViewportSize(TALL);
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Reihenfolge" : "Order";
    const entries = (values: readonly string[]) => values.map(value => ({ value, label: `${language === "de" ? "Eintrag" : "Entry"} ${value}` }));
    const options = entries(["a", "b", "c"]), rows = entries(["x", "y", "z"]);
    await forms.step("open", () => forms.open());
    await forms.step("load", () => forms.restore(backup("movable", title, { steps: [{ id: "page", title, blocks: [
      { id: "drink", kind: "single", label: `${title} 1`, appearance: "buttons", options },
      { id: "grid", kind: "matrix", label: `${title} 2`, rows, options: entries(["low", "high"]) },
    ] }] })));
    for (const { question, field, prefix, items } of [
      { question: "drink", field: "optionLines", prefix: "forms-play-inspector.option", items: options },
      { question: "grid", field: "rowLines", prefix: "forms-play-inspector.row", items: rows },
    ]) await forms.step(`move ${field}`, async () => {
      const [first, second, third] = items as [Entry, Entry, Entry];
      const lines = `forms-play-inspector.question.${field}.control`;
      const reads = async (order: readonly Entry[]) => {
        await forms.reveal(await forms.panel("inspection"), lines);
        await expect(forms.textbox(lines)).toHaveValue(order.map(item => item.label).join("\n"));
      };
      const button = async (item: Entry, direction: "up" | "down") => {
        await forms.expand(`${prefix}.${item.value}`);
        const found = await forms.reveal(await forms.panel("inspection"), `${prefix}.${item.value}.${direction}`);
        await expect(found).toHaveAccessibleName(forms.label(direction === "up" ? "moveUp" : "moveDown"));
        return found;
      };
      const press = async (item: Entry, direction: "up" | "down") => {
        const found = await button(item, direction);
        await found.focus();
        await found.press("Enter");
      };
      await forms.select(forms.block(question));
      await reads(items);
      await expect(await button(first, "up")).toBeDisabled();
      await expect(await button(third, "down")).toBeDisabled();
      await press(first, "down");
      await reads([second, first, third]);
      await press(third, "up");
      await reads([second, third, first]);
      await forms.history("undo");
      await reads([second, first, third]);
      await forms.history("undo");
      await reads(items);
    });
  });

  test("a pasted list of choices drops empty and repeated lines", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Getränk" : "Drink";
    const names = language === "de" ? ["Tee", "Kaffee", "Wasser"] : ["Tea", "Coffee", "Water"];
    const [tea, coffee, water] = names as [string, string, string];
    const lines = "forms-play-inspector.question.optionLines.control";
    await forms.step("open", () => forms.open());
    await forms.step("paste", async () => {
      await forms.restore(backup("pasted", title, { steps: [{ id: "page", title, blocks: [{ id: "drink", kind: "single", label: title, appearance: "buttons", options: [{ value: "old", label: title }] }] }] }));
      await forms.select(forms.block("drink"));
      await forms.reveal(await forms.panel("inspection"), lines);
      await forms.clearClipboard();
      await page.evaluate(text => navigator.clipboard.writeText(text), [tea, "", coffee, tea, "   ", water].join("\n"));
      await forms.textbox(lines).click();
      await page.keyboard.press("ControlOrMeta+a");
      await page.keyboard.press("ControlOrMeta+v");
      await page.keyboard.press("Tab");
      await expect(forms.textbox(lines)).toHaveValue(names.join("\n"));
    });
    await forms.step("three choices are offered", async () => {
      await forms.mode("fill");
      await expect(forms.node("forms-try.drink.select").getByRole("radio")).toHaveText(names);
    });
  });

  test("a file above the limit is refused and a small one is submitted", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Anhang" : "Attachment";
    const large = "large.txt", small = "small.txt";
    const input = forms.node("forms-try.attachment.input");
    const limit = `${MAX_FILE_BYTES / 1024} KiB`;
    await forms.step("open", () => forms.open());
    await forms.step("load", async () => {
      await forms.restore(backup("upload", title, { steps: [{ id: "page", title, blocks: [{ id: "attachment", kind: "file", label: title, required: true }] }] }));
      await forms.mode("fill");
      await expect(input).toHaveAccessibleName(title);
    });
    await forms.step("too large", async () => {
      await input.setInputFiles({ name: large, mimeType: "text/plain", buffer: Buffer.alloc(MAX_FILE_BYTES + 1, "x") });
      await expect(forms.respondent.getByRole("alert")).toHaveText(forms.label("fileTooLarge").replace("{{name}}", large).replace("{{size}}", `${MAX_FILE_BYTES / 1024 + 1} KiB`).replace("{{limit}}", limit));
    });
    await forms.step("small", async () => {
      await input.setInputFiles({ name: small, mimeType: "text/plain", buffer: Buffer.from("Ada") });
      await expect(forms.respondent.getByText(forms.label("fileAdded").replace("{{name}}", small), { exact: true })).toBeVisible();
      await expect(forms.respondent.getByRole("button", { name: forms.label("fileRemove").replace("{{name}}", small), exact: true })).toBeVisible();
      await expect(forms.respondent.getByRole("alert")).toHaveCount(0);
    });
    await forms.step("submit", async () => {
      await forms.press("submit");
      const responses = await forms.storedResponses();
      expect(responses).toHaveLength(1);
      expect(responses[0]!.answers.find(answer => answer.questionId === "attachment")?.value).toMatchObject({ name: small });
      await forms.view("single");
      await expect(forms.node("forms-responses")).toContainText(small);
    });
  });

  test("sort responses by a question beyond the thirtieth", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Vierzig Fragen" : "Forty questions";
    const label = (number: number) => `${language === "de" ? "Frage" : "Question"} ${number}`;
    const blocks = Array.from({ length: 40 }, (_, index) => ({ id: `q-${index + 1}`, kind: index ? "number" : "text", label: label(index + 1) }));
    const responses = ([["Ada", 20], ["Grace", 100], ["Linus", 3]] as const).map(([name, number], index) => ({
      id: `response-${index + 1}`, submittedAt: 1_700_000_000_000 + index * 60_000, definitionVersion: "1",
      answers: [{ questionId: "q-1", label: label(1), kind: "text", value: name }, { questionId: "q-35", label: label(35), kind: "number", value: number }],
    }));
    const results = forms.node("forms-responses");
    const table = results.getByRole("grid");
    const rows = table.locator("[data-table-row-index]");
    await forms.step("open", () => forms.open());
    await forms.step("load", async () => {
      await forms.restore(backup("forty", title, { steps: [{ id: "page", title, blocks }] }, responses));
      await forms.mode("responses");
      await forms.view("table");
      await expect(rows).toContainText(["Linus", "Grace", "Ada"]);
    });
    await forms.step("sort by question 35", async () => {
      const sort = forms.node("forms-responses.sort");
      await expect(sort).toHaveAccessibleName(forms.label("sortBy"));
      await results.getByRole("button", { name: forms.label("laterSortChoices"), exact: true }).click();
      await forms.choose(sort, label(35));
      await expect(rows).toContainText(["Grace", "Ada", "Linus"]);
    });
    await forms.step("reverse", async () => {
      await forms.node("forms-responses.direction").click();
      await expect(rows).toContainText(["Linus", "Ada", "Grace"]);
    });
    await forms.step("show the sorted column", async () => {
      for (const first of [9, 17, 25, 33]) {
        await results.getByRole("button", { name: forms.label("nextQuestions"), exact: true }).click();
        await expect(table.getByRole("columnheader", { name: label(first), exact: true })).toBeVisible();
      }
      await expect(table.getByRole("columnheader", { name: label(35), exact: true })).toBeVisible();
    });
  });

  test("import several hundred responses from a table", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const table = [
      ["responseId", "submittedAt", "definitionVersion", "answer:name", "answer:pet", "answer:stars"],
      ...Array.from({ length: BULK_RESPONSES }, (_, index) => [`bulk-${index + 1}`, String(1_700_000_000_000 + index * 1_000), "1", `Person ${index + 1}`, "no", "4"]),
    ].map(row => row.join(",")).join("\n");
    await forms.step("open", () => forms.open());
    await forms.step("load form", () => forms.restore(form));
    await forms.step("import with visible progress", async () => {
      await forms.mode("responses");
      await page.evaluate(() => {
        const state = window as unknown as { importProgress: boolean };
        state.importProgress = false;
        new MutationObserver((_, observer) => {
          if (!document.querySelector("[data-semio-command-stall]")) return;
          state.importProgress = true;
          observer.disconnect();
        }).observe(document.body, { childList: true, subtree: true });
      });
      const started = performance.now();
      await forms.importAnswers(Buffer.from(table), "form.responses.csv");
      await expect(page.locator("[data-semio-transient-notice]").filter({ hasText: tableImportFeedback.complete[language] })).toBeVisible({ timeout: 150_000 });
      const elapsed = performance.now() - started, shown = await page.evaluate(() => (window as unknown as { importProgress: boolean }).importProgress);
      info.annotations.push({ type: "bulk import", description: `${elapsed.toFixed(1)} ms, progress ${shown ? "shown" : "not shown"}` });
      if (elapsed > 2 * commandStall.stallBoundMs) expect(shown, "a long import shows progress").toBe(true);
    });
    await forms.step("every response is there", async () => {
      await forms.view("single");
      await expect(forms.node("forms-responses.position")).toContainText(`1 / ${BULK_RESPONSES}`);
    });
  });

  test("a form outside its opening times says so", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const notice = (key: "closedAt" | "opensAt", year: number) => forms.label(key).replace("{day}", language === "de" ? `01.01.${year}` : `${year}-01-01`).replace("{clock}", "00:00");
    const schedule = async (field: "closesAt" | "opensAt", year: number) => {
      await forms.restore(journeyForm(language));
      const key = `forms-play-inspector.form.${field}.control`;
      await forms.section("settings", key);
      await forms.property(key, `${year}-01-01T00:00`);
      await forms.mode("fill");
    };
    const refused = async (text: string) => {
      await expect(forms.node("forms-try.schedule")).toHaveText(text);
      for (const button of ["start", "next", "submit"]) await expect(forms.node(`forms-try.${button}`)).toHaveCount(0);
    };
    await forms.step("open", () => forms.open());
    await forms.step("closing date in the past", async () => { await schedule("closesAt", 2000); await refused(notice("closedAt", 2000)); });
    await forms.step("still closed after reload", async () => { await forms.reload(); await forms.mode("fill"); await refused(notice("closedAt", 2000)); });
    await forms.step("opening date in the future", async () => {
      await forms.mode("design");
      await schedule("opensAt", 2999);
      await refused(notice("opensAt", 2999));
    });
  });

  test("shuffled choices keep their order across pages and a reload", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    const title = language === "de" ? "Gemischt" : "Shuffled";
    const authored = Array.from({ length: 8 }, (_, index) => `${language === "de" ? "Wahl" : "Choice"} ${index + 1}`);
    const radios = forms.node("forms-try.pick.select").getByRole("radio");
    const shown = async () => (await radios.allTextContents()).map(text => text.trim());
    let order: string[] = [];
    await forms.step("open", () => forms.open());
    await forms.step("shuffle choices", async () => {
      await forms.restore(backup("shuffled", title, { steps: [
        { id: "first", title, blocks: [{ id: "pick", kind: "single", label: title, appearance: "buttons", options: authored.map((label, index) => ({ value: `c${index}`, label })) }] },
        { id: "second", title: `${title} 2`, blocks: [{ id: "comment", kind: "text", label: `${title} 2` }] },
      ] }));
      const toggle = "forms-play-inspector.form.shuffleOptions.control";
      await (await forms.section("settings", toggle)).click();
      await expect(forms.node(toggle)).toHaveAttribute("aria-pressed", "true");
      await forms.mode("fill");
      await expect(radios).toHaveCount(authored.length);
      await expect.poll(shown).not.toEqual(authored);
      order = await shown();
      expect(sorted(order)).toEqual(sorted(authored));
    });
    await forms.step("another page and back", async () => {
      await forms.press("next");
      await expect(forms.answer("comment")).toBeVisible();
      await forms.press("back");
      await expect(radios).toHaveText(order);
    });
    await forms.step("after a reload", async () => {
      await forms.reload();
      await forms.mode("fill");
      await expect(radios).toHaveText(order);
    });
  });
});

type Entry = { value: string; label: string };
type Step = ReturnType<typeof journeyForm>["definition"]["steps"][number];

/** 🐾️ The journey form answered along its shortest path. */
async function answerWithoutPet(forms: Forms): Promise<void> {
  const form = journeyForm(forms.language);
  await forms.press("start");
  await forms.write("name", "Ada");
  await forms.choice("pet", form.definition.steps[0]!.blocks[1]!.options![1]!.label).click();
  await forms.press("next");
  await forms.choice("stars", "4 ★").click();
  await forms.press("next");
  await forms.press("submit");
  await expect(forms.node("forms-try.thanks.title")).toBeVisible();
}
