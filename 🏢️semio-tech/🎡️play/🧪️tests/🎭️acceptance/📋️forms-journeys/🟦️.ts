/** 📋️ Acceptance journeys of the Forms plugin in a running Play pane, each in English and German, each from an empty browser
 * profile, with a picture per step and no console error. Selectors live in `🧰️driver`, texts and data in the fixture. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { largeForm } from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🐘️scale/🏭️generator/🟦️.ts";
import { responseReport } from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/📊️report/🟦️.ts";
import { THEME_BACKGROUNDS, themeAccent, themeContrast } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎨️ThemeScopeHost/🌈️scope/🟦️.ts";
import { backup, calculationForm, everyKindForm, expect, Forms, test, journeyForm, journeys, localize, parseCsv, percentile, quizForm, repository, signatureForm, template, type Language } from "./🧰️driver/🟦️.ts";

const JOURNEY_TIMEOUT_MS = 240_000;
const TALL = { width: 1440, height: 2600 };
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
    });
  });

  test("answer with the keyboard alone", async ({ page }, info) => {
    const forms = new Forms(page, language, info), form = journeyForm(language);
    const [about, , finish] = form.definition.steps as [Step, Step, Step];
    const enter = async (button: string) => { await forms.tabTo(forms.node(`forms-try.${button}`)); await page.keyboard.press("Enter"); };
    await forms.step("open", () => forms.open());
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
      await forms.tabTo(row);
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
    await forms.step("open", async () => { await forms.open(); await expect(page.locator("html")).toHaveAttribute("data-ui-appearance", colorScheme); });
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

  test("unfinished answers survive a reload", async ({ page }, info) => {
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
      await forms.restore(large);
      await forms.expectTotals(scale.expect.form.pages, scale.expect.form.questions);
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
    await author.step("import", async () => { await author.importAnswers(file); expect(await author.storedResponses()).toHaveLength(1); });
    await author.step("import again", async () => {
      await author.importAnswers(file);
      await page.waitForTimeout(3_000);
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
});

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
