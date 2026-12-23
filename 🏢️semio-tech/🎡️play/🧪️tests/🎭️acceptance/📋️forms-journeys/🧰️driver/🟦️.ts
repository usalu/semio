/** 🕹️ One Forms pane, driven the way a person drives it. Every selector of the journeys lives here; every text comes from
 * the fixture. Each `step` leaves a screenshot and fails on any console error, page error, refused input or failed request. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { Locator, Page, TestInfo } from "@playwright/test";
import { expect, test } from "../../../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
import journeys from "../../🧫️fixtures/📋️forms/🗺️journeys/🔣️.json" with { type: "json" };
import { backup, journeyForm, localize, type Backup, type Language } from "./💾️backup/🟦️.ts";
import { parseCsv } from "./🔣️csv/🟦️.ts";

const repository = join(import.meta.dirname, "../../../../../..");

export { journeys, backup, journeyForm, localize, parseCsv, repository, type Backup, type Language };
export interface Template { id: string; title: string; definition: Backup["definition"] }
export function template(id: string, language: Language): Template {
  const folder = (journeys.templateFolders as Record<string, string>)[id]!;
  return localize(JSON.parse(readFileSync(join(repository, journeys.templateRoot, folder, "🔣️.json"), "utf8")), language) as Template;
}

/** 👂️ Everything a page complains about, shared by all pages of one journey. */
export class Complaints {
  readonly list: string[] = [];
  private navigating = false;
  watch(page: Page, name: string): void {
    page.on("pageerror", error => this.list.push(`${name} pageerror ${error.name}: ${error.message}`));
    page.on("console", message => {
      if (message.type() === "error" || /^input #\d+ .* refused: /.test(message.text())) this.list.push(`${name} console ${message.text().slice(0, 2000)}`);
    });
    page.on("response", response => { if (response.status() >= 400) this.list.push(`${name} ${response.status()} ${response.url()}`); });
    page.on("requestfailed", request => {
      const error = request.failure()?.errorText ?? "failed";
      if (!page.isClosed() && !(this.navigating && error.includes("ERR_ABORTED"))) this.list.push(`${name} ${error} ${request.url()}`);
    });
  }
  async during(navigation: () => Promise<unknown>): Promise<void> {
    this.navigating = true;
    try { await navigation(); } finally { this.navigating = false; }
  }
}

export class Forms {
  scope!: Locator;
  private shot = 0;
  constructor(readonly page: Page, readonly language: Language, private readonly info: TestInfo, readonly complaints = new Complaints(), private readonly name = "a") {
    complaints.watch(page, name);
  }

  label(key: keyof typeof journeys.labels): string {
    return journeys.labels[key][this.language];
  }

  /** 🪜️ One journey step: act, require a quiet console, take the picture. */
  async step(title: string, act: () => Promise<void>): Promise<void> {
    await test.step(title, act);
    expect(this.complaints.list, `console after "${title}"`).toEqual([]);
    const file = this.info.outputPath(`${this.name}-${String(++this.shot).padStart(2, "0")}-${title.replace(/[^a-z0-9]+/gi, "-")}.png`);
    await this.page.screenshot({ path: file });
    await this.info.attach(`${this.name} ${this.shot} ${title}`, { path: file, contentType: "image/png" });
  }

  /** 🚪️ `FORMS_JOURNEY_PATH` points the journeys at another host of the same pane, such as `/?plugin=forms`. */
  async open(): Promise<void> {
    await this.page.goto(process.env.FORMS_JOURNEY_PATH ?? `./#${journeys.pane}`, { waitUntil: "domcontentloaded" });
    await this.ready();
  }
  async reload(): Promise<void> {
    await this.complaints.during(async () => { await this.page.reload({ waitUntil: "domcontentloaded" }); await this.ready(); });
  }
  private async ready(): Promise<void> {
    await expect(this.page.locator(`[data-shell-id="${journeys.pane}"][data-shell-ready], html[data-semio-os-ready]`).first()).toBeAttached({ timeout: 180_000 });
    const pane = this.page.locator(`[data-layered-pane="${journeys.pane}"]`);
    this.scope = (await pane.count()) > 0 ? pane : this.page.locator("body");
    await expect(this.scope.locator(`[data-surface-id="${journeys.surfaces.builder}"], [data-ui-node-key="forms-try"]`).first()).toBeVisible({ timeout: 120_000 });
    const skip = this.page.locator(`[id="${journeys.introductionSkip}"]`);
    if (await skip.count()) await skip.first().click();
  }

  node(key: string): Locator {
    return this.scope.locator(`[data-ui-node-key="${key}"]`);
  }
  /** 🔤️ The editable element of a keyed control, whether the key sits on it or around it. */
  textbox(key: string): Locator {
    return this.node(key).and(this.page.locator("input, textarea")).or(this.node(key).getByRole("textbox")).first();
  }
  async type(key: string, value: string): Promise<void> {
    const box = this.textbox(key);
    await box.fill(value);
    await box.press("Tab");
  }
  async mode(mode: keyof typeof journeys.modes): Promise<void> {
    const button = this.page.locator(`[id="${journeys.modes[mode]}"]`).first();
    await button.click();
    await expect(button).toHaveAttribute("aria-pressed", "true");
  }
  async panel(panel: keyof typeof journeys.panels): Promise<Locator> {
    const id = journeys.panels[panel];
    const open = this.scope.locator(`[data-slot="panel"][data-active-tab-id="${id}"][data-panel-visible="true"]`).first();
    if (!(await open.isVisible())) await this.scope.locator(`[id="${id}"]`).first().click();
    await expect(open).toBeVisible();
    return open;
  }
  /** 📜️ Scrolls a windowed panel until the keyed row is materialised. */
  async reveal(panel: Locator, key: string): Promise<Locator> {
    const row = this.node(key);
    await panel.hover();
    for (let turn = 0; turn < 60 && !(await row.isVisible()); turn++) await this.page.mouse.wheel(0, turn < 30 ? 400 : -400);
    await expect(row).toBeVisible();
    return row;
  }

  //#region 🧱️Design
  get builder(): Locator { return this.scope.locator(`[data-surface-id="${journeys.surfaces.builder}"]`); }
  get steps(): Locator { return this.builder.locator("[data-step-id]"); }
  get blocks(): Locator { return this.builder.locator("[data-block-id]"); }
  block(id: string): Locator { return this.builder.locator(`[data-block-id="${id}"]`); }
  async ids(rows: Locator, attribute: "data-block-id" | "data-step-id"): Promise<string[]> {
    return rows.evaluateAll((elements, name) => elements.map(element => element.getAttribute(name)!), attribute);
  }
  async select(row: Locator): Promise<void> {
    await row.locator("[data-bl-focus]").first().click();
  }
  async addStep(): Promise<string> {
    const before = await this.ids(this.steps, "data-step-id");
    await this.builder.getByRole("button", { name: this.label("addStep"), exact: true }).first().click();
    await expect(this.steps).toHaveCount(before.length + 1);
    return (await this.ids(this.steps, "data-step-id")).find(id => !before.includes(id))!;
  }
  async addQuestion(step: string, kind: string): Promise<string> {
    await this.select(this.builder.locator(`[data-step-id="${step}"]`));
    const before = await this.ids(this.blocks, "data-block-id");
    await this.builder.locator(`[data-block-kind="${kind}"]`).click();
    await expect(this.blocks).toHaveCount(before.length + 1);
    return (await this.ids(this.blocks, "data-block-id")).find(id => !before.includes(id))!;
  }
  async clearSteps(): Promise<void> {
    while (await this.steps.count()) {
      const count = await this.steps.count();
      await this.steps.first().getByRole("button", { name: new RegExp(`^${this.label("delete")}:`) }).first().click();
      await expect(this.steps).toHaveCount(count - 1);
    }
  }
  async property(key: string, value: string): Promise<void> {
    await this.panel("inspection");
    await this.type(key, value);
    await expect(this.textbox(key)).toHaveValue(value);
  }
  /** 🧮️ The page and question totals the inspection panel states for the whole form. */
  async expectTotals(steps: number, questions: number): Promise<void> {
    await this.panel("inspection");
    await expect(this.node("forms-play-inspector.steps")).toContainText(String(steps), { timeout: 60_000 });
    await expect(this.node("forms-play-inspector.questions")).toContainText(String(questions), { timeout: 60_000 });
  }
  async history(direction: "undo" | "redo"): Promise<void> {
    await this.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await this.page.keyboard.press(direction === "undo" ? "ControlOrMeta+z" : "ControlOrMeta+Shift+z");
  }
  //#endregion 🧱️Design

  //#region 💾️Files
  private async transfer(row: "import" | "export-json" | "export"): Promise<Locator> {
    const panel = await this.panel("artifact");
    const item = this.node(`forms-play-document.transfer.${row}`);
    if (!(await item.isVisible())) await panel.getByText(this.label("actions"), { exact: true }).click();
    await expect(item).toBeVisible();
    return item;
  }
  private async choose(row: Locator, name: string, buffer: Buffer): Promise<void> {
    const [chooser] = await Promise.all([this.page.waitForEvent("filechooser"), row.click()]);
    await chooser.setFiles({ name, mimeType: "application/json", buffer });
  }
  /** 📂️ Picks a file, reads the preview and applies it, choosing it again when the preview could not hold it. */
  async restore(file: Backup | Buffer): Promise<void> {
    const buffer = Buffer.isBuffer(file) ? file : Buffer.from(JSON.stringify(file));
    await this.choose(await this.transfer("import"), "form.json", buffer);
    const apply = this.node("forms-play-document.transfer.apply");
    await expect(apply).toBeVisible({ timeout: 120_000 });
    if ((await apply.textContent())?.includes(this.label("importApplyAgain"))) await this.choose(apply, "form.json", buffer);
    else await apply.click();
    await expect(this.node("forms-play-document.transfer.cancel")).toHaveCount(0, { timeout: 120_000 });
  }
  async download(control: Locator): Promise<{ name: string; bytes: Buffer }> {
    const [file] = await Promise.all([this.page.waitForEvent("download", { timeout: 120_000 }), control.click()]);
    return { name: file.suggestedFilename(), bytes: readFileSync(await file.path()) };
  }
  async backupFile(): Promise<{ name: string; bytes: Buffer; document: Backup }> {
    const file = await this.download(await this.transfer("export-json"));
    return { ...file, document: JSON.parse(file.bytes.toString("utf8")) as Backup };
  }
  async responseFile(format: "csv" | "json"): Promise<{ name: string; bytes: Buffer }> {
    await this.mode("responses");
    return this.download(this.node(`forms-responses.export-${format}`));
  }
  async storedResponses(): Promise<Backup["responses"]> {
    return JSON.parse((await this.responseFile("json")).bytes.toString("utf8")) as Backup["responses"];
  }
  //#endregion 💾️Files

  //#region ✍️Answering
  get respondent(): Locator { return this.node("forms-try"); }
  async press(button: "start" | "next" | "back" | "submit" | "respond-again"): Promise<void> {
    await this.node(`forms-try.${button}`).click();
  }
  answer(question: string): Locator { return this.textbox(`forms-try.${question}.input`); }
  async write(question: string, value: string): Promise<void> {
    await this.type(`forms-try.${question}.input`, value);
    await expect(this.answer(question)).toHaveValue(value);
  }
  choice(question: string, name: string): Locator {
    return this.node(`forms-try.${question}.select`).getByRole("radio", { name, exact: true });
  }
  async expectStep(title: string): Promise<void> {
    await expect(this.node("forms-try.step-title")).toHaveText(title);
  }
  async expectQuiet(): Promise<void> {
    await expect(this.respondent.locator('[aria-invalid="true"]')).toHaveCount(0);
    await expect(this.node("forms-try.problems")).toHaveCount(0);
    await expect(this.respondent.getByText(this.label("errorRequired"))).toHaveCount(0);
  }
  //#endregion ✍️Answering

  //#region 🔎️Checks
  /** ⌨️ Moves focus with Tab alone until `target` holds it. */
  async tabTo(target: Locator): Promise<void> {
    await expect(target).toBeVisible();
    const focused = () => target.evaluate(element => element === document.activeElement || element.contains(document.activeElement));
    for (let turn = 0; turn < 250 && !(await focused()); turn++) await this.page.keyboard.press("Tab");
    expect(await focused(), "reachable with Tab").toBe(true);
  }
  async accessibility(tags: readonly string[]): Promise<void> {
    const source = readFileSync(createRequire(join(repository, "package.json")).resolve("axe-core/axe.min.js"), "utf8");
    await this.page.evaluate(source);
    const violations = await this.page.evaluate(async ({ selector, values }) => {
      const axe = (window as unknown as { axe: { run(root: Element, options: unknown): Promise<{ violations: { id: string; help: string; nodes: { target: unknown[] }[] }[] }> } }).axe;
      const found = await axe.run(document.querySelector(selector) ?? document.body, { runOnly: { type: "tag", values } });
      return found.violations.map(violation => `${violation.id}: ${violation.help} @ ${violation.nodes.slice(0, 3).map(node => node.target.join(" ")).join(" | ")}`);
    }, { selector: `[data-layered-pane="${journeys.pane}"]`, values: [...tags] });
    expect(violations).toEqual([]);
  }
  /** ⏱️ Milliseconds from each keydown to the second frame after it. */
  async keystrokeLatencies(target: Locator, text: string): Promise<number[]> {
    await target.click();
    await this.page.evaluate(() => {
      const state = window as unknown as { keyLatencies: number[] };
      state.keyLatencies = [];
      addEventListener("keydown", () => { const start = performance.now(); requestAnimationFrame(() => requestAnimationFrame(() => state.keyLatencies.push(performance.now() - start))); }, { capture: true });
    });
    await target.pressSequentially(text, { delay: 40 });
    await expect.poll(() => this.page.evaluate(() => (window as unknown as { keyLatencies: number[] }).keyLatencies.length)).toBeGreaterThanOrEqual(text.length);
    return this.page.evaluate(() => (window as unknown as { keyLatencies: number[] }).keyLatencies);
  }
  /** 🎞️ Frame intervals while the wheel turns over `target`. */
  async scrollFrames(target: Locator, turns: number): Promise<number[]> {
    await target.hover();
    await this.page.evaluate(() => {
      const state = window as unknown as { frames: number[]; sampling: boolean };
      state.frames = [];
      state.sampling = true;
      let last = performance.now();
      const frame = (now: number) => { state.frames.push(now - last); last = now; if (state.sampling) requestAnimationFrame(frame); };
      requestAnimationFrame(frame);
    });
    for (let turn = 0; turn < turns; turn++) { await this.page.mouse.wheel(0, 600); await this.page.waitForTimeout(32); }
    return this.page.evaluate(() => { const state = window as unknown as { frames: number[]; sampling: boolean }; state.sampling = false; return state.frames; });
  }
  //#endregion 🔎️Checks
}

export const percentile = (values: readonly number[], share: number): number => [...values].sort((left, right) => left - right)[Math.min(values.length - 1, Math.floor(values.length * share))]!;

