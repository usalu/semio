/** 📋️ Acceptance journeys of the Forms plugin in a running Play pane, each in English and German, each from an empty browser
 * profile, with a picture per step and no console error. Selectors live in `🧰️driver`, texts and data in the fixture. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "../../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
import { largeForm } from "../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🐘️scale/🏭️generator/🟦️.ts";
import { backup, Forms, journeyForm, journeys, parseCsv, percentile, repository, template, type Language } from "./🧰️driver/🟦️.ts";

const JOURNEY_TIMEOUT_MS = 600_000;
const sorted = (values: readonly string[]) => [...values].sort();

for (const { browser, language } of journeys.locales as { browser: string; language: Language }[]) test.describe(`forms ${browser} journeys`, () => {
  test.use({ locale: browser, viewport: { width: 1440, height: 900 } });
  test.beforeEach(() => test.setTimeout(JOURNEY_TIMEOUT_MS));

  test("build a form from nothing", async ({ page }, info) => {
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
      const options = forms.scope.locator('[data-ui-node-key^="forms-play-inspector.option."][data-ui-node-key$=".label.control"]');
      const before = await options.count();
      await (await forms.reveal(await forms.panel("inspection"), "forms-play-inspector.options.add")).click();
      await expect(options).toHaveCount(before + 1);
      await expect(forms.block(questions.get("single")!)).toContainText(journeys.form.definition.steps[0]!.blocks[1]!.label[language]);
    });
    await forms.step("page condition", async () => {
      await forms.addQuestion(second, "text");
      await forms.select(forms.builder.locator(`[data-step-id="${second}"]`));
      const condition = "forms-play-inspector.condition.step.root";
      await (await forms.reveal(await forms.panel("inspection"), `${condition}.add`)).click();
      await expect(await forms.reveal(await forms.panel("inspection"), `${condition}.question`)).toBeVisible();
      await expect(forms.node(`${condition}.operator`)).toBeVisible();
    });
    await forms.step("question condition", async () => {
      const id = await forms.addQuestion(second, "number");
      await forms.select(forms.block(id));
      const condition = "forms-play-inspector.condition.question.root";
      await (await forms.reveal(await forms.panel("inspection"), `${condition}.add`)).click();
      await expect(await forms.reveal(await forms.panel("inspection"), `${condition}.question`)).toBeVisible();
    });
    const order = () => forms.ids(forms.blocks, "data-block-id");
    let before: string[] = [];
    await forms.step("reorder", async () => {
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

  test.fixme("add a welcome page and an answer rule, duplicate a question: no control for these in the sources yet", async ({ page }, info) => {
    const forms = new Forms(page, language, info);
    await forms.step("open", () => forms.open());
    await forms.step("welcome page", async () => {
      await forms.property(journeys.assumed.welcomeTitle, journeys.form.definition.welcome.title[language]);
      await forms.property(journeys.assumed.welcomeText, journeys.form.definition.welcome.text[language]);
      await expect(forms.node("forms-try.welcome.title")).toHaveText(journeys.form.definition.welcome.title[language]);
    });
    await forms.step("answer rule", async () => {
      await forms.select(forms.blocks.first());
      await forms.property(journeys.assumed.ruleMinLength, "3");
    });
    await forms.step("duplicate", async () => {
      const count = await forms.blocks.count();
      await forms.select(forms.blocks.first());
      await forms.blocks.first().locator("[data-bl-focus]").first().press("ControlOrMeta+d");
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
    });
    await forms.step("table", async () => {
      await forms.node("forms-responses.view-table").click();
      await expect(table.locator("[data-table-row-index]")).toHaveCount(journeys.responses.length);
    });
    await forms.step("single response", async () => {
      await forms.node("forms-responses.view-single").click();
      await expect(forms.node("forms-responses.position")).toContainText(`1 / ${journeys.responses.length}`);
      await forms.node("forms-responses.next").click();
      await expect(forms.node("forms-responses.position")).toContainText(`2 / ${journeys.responses.length}`);
    });
    await forms.step("search", async () => {
      await forms.node("forms-responses.view-table").click();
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
      await forms.node("forms-responses.view-single").click();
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
    await forms.step("open", () => forms.open());
    await forms.step("design", async () => { await forms.restore(form); await expect(forms.builder).toBeVisible(); await fits(); });
    await forms.step("fill", async () => {
      await forms.mode("fill");
      await forms.press("start");
      await forms.write("name", "Ada");
      await forms.node("forms-try.next").scrollIntoViewIfNeeded();
      await expect(forms.node("forms-try.next")).toBeInViewport();
      await fits();
    });
    await forms.step("responses", async () => { await forms.mode("responses"); await expect(forms.node("forms-responses")).toBeVisible(); await fits(); });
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
    await forms.step("responses table", async () => { await forms.node("forms-responses.view-table").click(); await audit(); });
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
    await forms.step("nothing was submitted", async () => expect(await forms.storedResponses()).toHaveLength(0));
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
});

type Step = ReturnType<typeof journeyForm>["definition"]["steps"][number];
