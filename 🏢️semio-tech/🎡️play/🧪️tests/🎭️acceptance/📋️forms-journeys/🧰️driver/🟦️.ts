/** 🕹️ One Forms pane, driven the way a person drives it. Every selector of the journeys lives here; every text comes from
 * the fixture. Each `step` leaves a screenshot and fails on any console error, page error, refused input or failed request. */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { Locator, Page, TestInfo } from "@playwright/test";
import { expect, test } from "../../../../🔨️modules/🧪️e2e/📦️release/🎭️fixture/🟦️.ts";
import journeys from "../../🧫️fixtures/📋️forms/🗺️journeys/🔣️.json" with { type: "json" };
import { backup, calculationForm, everyKindForm, journeyForm, localize, quizForm, signatureForm, type Backup, type Language } from "./💾️backup/🟦️.ts";
import { parseCsv } from "./🔣️csv/🟦️.ts";

const repository = join(import.meta.dirname, "../../../../../..");

export { expect, test, journeys, backup, calculationForm, everyKindForm, journeyForm, localize, parseCsv, quizForm, repository, signatureForm, type Backup, type Language };
export interface Template { id: string; title: string; definition: Backup["definition"] }
export function template(id: string, language: Language): Template {
  const folder = (journeys.templateFolders as Record<string, string>)[id]!;
  return localize(JSON.parse(readFileSync(join(repository, journeys.templateRoot, folder, "🔣️.json"), "utf8")), language) as Template;
}

/** 👂️ Everything a page complains about, shared by all pages of one journey. */
export class Complaints {
  readonly list: string[] = [];
  private navigating = false;
  private expectedRefusal: { name: string; action: string; reason: string; count: number } | undefined;
  watch(page: Page, name: string): void {
    page.on("pageerror", error => this.list.push(`${name} pageerror ${error.name}: ${error.message}`));
    page.on("console", message => {
      if (message.type() !== "error" && !/^input #\d+ .* refused: /.test(message.text())) return;
      const refusal = /^input #\d+ (\S+) refused: (\S+) \(/.exec(message.text());
      const expected = this.expectedRefusal;
      if (message.type() !== "error" && expected && expected.name === name && refusal?.[1] === expected.action && refusal[2] === expected.reason) { expected.count++; return; }
      this.list.push(`${name} console ${message.text().slice(0, 2000)}`);
    });
    page.on("response", response => { if (response.status() >= 400) this.list.push(`${name} ${response.status()} ${response.url()}`); });
    page.on("requestfailed", request => {
      const error = request.failure()?.errorText ?? "failed";
      if (!page.isClosed() && !(this.navigating && error.includes("ERR_ABORTED"))) this.list.push(`${name} ${error} ${request.url()}`);
    });
  }
  async expectInputRefusal(name: string, action: string, reason: string, work: () => Promise<void>): Promise<void> {
    if (this.expectedRefusal) throw Error("A refusal expectation is already active");
    const expected = { name, action, reason, count: 0 };
    this.expectedRefusal = expected;
    try {
      await work();
      if (expected.count !== 1) throw Error(`Expected one ${action} refusal, observed ${expected.count}`);
    } finally { this.expectedRefusal = undefined; }
  }
  async during(navigation: () => Promise<unknown>): Promise<void> {
    this.navigating = true;
    try { await navigation(); } finally { this.navigating = false; }
  }
}

export class Forms {
  scope!: Locator;
  readonly page: Page;
  readonly language: Language;
  readonly complaints: Complaints;
  private readonly info: TestInfo;
  private readonly name: string;
  private shot = 0;

  constructor(page: Page, language: Language, info: TestInfo, complaints = new Complaints(), name = "a") {
    this.page = page;
    this.language = language;
    this.info = info;
    this.complaints = complaints;
    this.name = name;
    complaints.watch(page, name);
    this.scope = page.locator("body");
  }

  label(key: keyof typeof journeys.labels): string {
    return journeys.labels[key][this.language];
  }

  async expectInputRefusal(action: string, reason: string, work: () => Promise<void>): Promise<void> {
    await this.complaints.expectInputRefusal(this.name, action, reason, work);
  }

  /** 🪜️ One journey step: act, require a quiet console, take the picture. */
  async step(title: string, act: () => Promise<void>): Promise<void> {
    await test.step(title, act);
    await this.expectHealthy(title);
    const file = this.info.outputPath(`${this.name}-${String(++this.shot).padStart(2, "0")}-${title.replace(/[^a-z0-9]+/gi, "-")}.png`);
    await this.page.screenshot({ path: file });
    await this.info.attach(`${this.name} ${this.shot} ${title}`, { path: file, contentType: "image/png" });
  }

  /** 🩺️ Requires a usable session, preserving visible recovery and console diagnostics in the failure. */
  async expectHealthy(title: string): Promise<void> {
    await this.expectRecoveryClosed();
    expect(this.complaints.list, `console after "${title}"`).toEqual([]);
  }

  private get recovery(): Locator { return this.page.locator("[data-plugin-recovery]:visible"); }

  private async expectRecoveryClosed(): Promise<void> {
    expect(await this.recovery.allTextContents(), "Plugin Recovery appeared").toEqual([]);
  }

  /** 🚪️ `FORMS_JOURNEY_PATH` points the journeys at another host of the same pane, such as `/?plugin=forms`. */
  async open(url = process.env.FORMS_JOURNEY_PATH ?? `./#${journeys.pane}`): Promise<void> {
    await this.page.goto(url, { waitUntil: "domcontentloaded" });
    await this.ready();
  }
  async reload(): Promise<void> {
    await this.complaints.during(async () => { await this.page.reload({ waitUntil: "domcontentloaded" }); await this.ready(); });
  }
  private async ready(): Promise<void> {
    const shell = this.page.locator(`[data-shell-id="${journeys.pane}"][data-shell-ready], html[data-semio-os-ready]`);
    await expect(shell.or(this.recovery).first()).toBeAttached({ timeout: 180_000 });
    await this.expectRecoveryClosed();
    const pane = this.page.locator(`[data-layered-pane="${journeys.pane}"]`);
    this.scope = (await pane.count()) > 0 ? pane : this.page.locator("body");
    const surface = this.scope.locator(`[data-surface-id="${journeys.surfaces.builder}"]:visible, [data-ui-node-key="forms-try"]:visible`);
    await expect(surface.or(this.recovery).first()).toBeVisible({ timeout: 120_000 });
    await this.expectRecoveryClosed();
    await this.uncovered();
    const skip = this.page.locator(`[id="${journeys.introductionSkip}"]`);
    if (await skip.count()) await skip.first().click();
  }

  /** 🫥️ Waits until no opening or loading cover keeps input from the document. */
  async uncovered(): Promise<void> {
    await expect(this.page.locator("[data-semio-document-switch]"), "the document cover lifts").toHaveCount(0, { timeout: 20_000 });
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
  /** 🍞️ Closes the notices lying over the navigation bar; each one stays on the journey as a `notice` annotation. */
  async dismissNotices(): Promise<void> {
    const notices = this.page.locator("[data-semio-transient-notice]");
    for (let left = await notices.count(); left > 0; left--) {
      const notice = notices.first();
      const text = await notice.innerText({ timeout: 1_000 }).catch(() => "");
      if (!text) return;
      this.info.annotations.push({ type: "notice", description: `${this.name}: ${text.replaceAll("\n", " ")}` });
      await notice.getByRole("button", { name: /^(Close|Schließen):/ }).click({ timeout: 2_000 }).catch(() => undefined);
    }
  }
  /** 🪟️ Closes the open side panels, which float over the windows and take their clicks. */
  async closePanels(): Promise<void> {
    await this.dismissNotices();
    const open = this.scope.locator('[data-slot="panel"][data-panel-visible="true"]');
    for (const id of await open.evaluateAll(panels => panels.map(panel => panel.getAttribute("data-active-tab-id")!))) {
      await this.scope.locator(`[id="${id}"]`).first().click();
      await expect(this.scope.locator(`[data-slot="panel"][data-active-tab-id="${id}"][data-panel-visible="true"]`)).toHaveCount(0);
    }
  }
  async mode(mode: keyof typeof journeys.modes): Promise<void> {
    await this.closePanels();
    const button = this.page.locator(`[id="${journeys.modes[mode]}"]`).first();
    await button.click();
    await expect(button).toHaveAttribute("aria-pressed", "true");
  }
  async panel(panel: keyof typeof journeys.panels): Promise<Locator> {
    await this.dismissNotices();
    const id = journeys.panels[panel];
    const open = this.scope.locator(`[data-slot="panel"][data-active-tab-id="${id}"][data-panel-visible="true"]`).first();
    if (!(await open.isVisible())) await this.scope.locator(`[id="${id}"]`).first().click();
    await expect(open).toBeVisible();
    return open;
  }
  /** 📜️ Scrolls a windowed panel until the keyed row is materialised. */
  async reveal(panel: Locator, key: string): Promise<Locator> {
    return this.scrollTo(panel, this.node(key));
  }
  async scrollTo(container: Locator, row: Locator): Promise<Locator> {
    await container.hover();
    for (let turn = 0; turn < 60 && !(await row.isVisible()); turn++) await this.page.mouse.wheel(0, turn < 30 ? 400 : -400);
    await expect(row).toBeVisible();
    return row;
  }
  /** 🗂️ Opens a collapsed inspector section and returns the keyed row inside it. */
  async section(title: keyof typeof journeys.labels, key: string): Promise<Locator> {
    const panel = await this.panel("inspection");
    if (!(await this.node(key).isVisible())) await this.scrollTo(panel, panel.getByText(this.label(title), { exact: true }).first());
    if (!(await this.node(key).isVisible())) await panel.getByText(this.label(title), { exact: true }).first().click();
    return this.reveal(panel, key);
  }
  /** 🌳️ Unfolds a collapsed group row of a panel. */
  async expand(key: string): Promise<void> {
    const row = await this.reveal(await this.panel("inspection"), key);
    if ((await row.getAttribute("aria-expanded")) === "false") { await row.focus(); await row.press("ArrowRight"); }
    await expect(row).toHaveAttribute("aria-expanded", "true");
  }
  /** 🔽️ Picks an option of a menu select by its accessible name. */
  async choose(control: Locator, option: string): Promise<void> {
    await control.click();
    await this.page.getByRole("option", { name: option, exact: true }).click();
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
    await this.closePanels();
    await row.locator("[data-bl-focus]").first().click();
  }
  async addStep(): Promise<string> {
    await this.closePanels();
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
    await this.closePanels();
    while (await this.steps.count()) {
      const count = await this.steps.count();
      await this.steps.first().getByRole("button", { name: new RegExp(`^${this.label("delete")}:`) }).first().click();
      await expect(this.steps).toHaveCount(count - 1);
    }
  }
  async property(key: string, value: string): Promise<void> {
    await this.reveal(await this.panel("inspection"), key);
    await this.type(key, value);
    await expect(this.textbox(key)).toHaveValue(value);
    await this.page.waitForTimeout(Number(process.env.FORMS_JOURNEY_SETTLE_MS ?? 0));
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
  private async transfer(row: "import" | "export-json" | "export" | "copy-link"): Promise<Locator> {
    const panel = await this.panel("artifact");
    const item = this.node(`forms-play-document.transfer.${row}`);
    if (!(await item.isVisible())) await panel.getByText(this.label("actions"), { exact: true }).click();
    await expect(item).toBeVisible();
    return item;
  }
  private async pick(row: Locator, name: string, buffer: Buffer): Promise<void> {
    const [chooser] = await Promise.all([this.page.waitForEvent("filechooser"), row.click()]);
    await chooser.setFiles({ name, mimeType: name.endsWith(".csv") ? "text/csv" : "application/json", buffer });
  }
  /** 📂️ Picks a file, reads the preview and applies it, choosing it again when the preview could not hold it. */
  async restore(file: Backup | Buffer): Promise<void> {
    const buffer = Buffer.isBuffer(file) ? file : Buffer.from(JSON.stringify(file));
    await this.pick(await this.transfer("import"), "form.json", buffer);
    const apply = this.node("forms-play-document.transfer.apply");
    await expect(apply).toBeVisible({ timeout: 120_000 });
    if ((await apply.textContent())?.includes(this.label("importApplyAgain"))) await this.pick(apply, "form.json", buffer);
    else await apply.click();
    await expect(this.node("forms-play-document.transfer.cancel")).toHaveCount(0, { timeout: 120_000 });
    await this.uncovered();
    await this.closePanels();
  }
  async importAnswers(bytes: Buffer, name = "form.answers.json"): Promise<void> {
    await this.mode("responses");
    await this.pick(this.node("forms-responses.import"), name, bytes);
  }
  async clipboard(): Promise<string> {
    return this.page.evaluate(() => navigator.clipboard.readText());
  }
  async clearClipboard(): Promise<void> {
    await this.page.context().grantPermissions(["clipboard-read", "clipboard-write"]);
    await this.page.evaluate(() => navigator.clipboard.writeText(""));
  }
  async copyLink(): Promise<string> {
    await this.clearClipboard();
    await (await this.transfer("copy-link")).click();
    await expect.poll(() => this.clipboard()).toContain("open=1.");
    return this.clipboard();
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
    await this.mode("responses");
    if (await this.node("forms-responses.export-json").isDisabled()) return [];
    return JSON.parse((await this.responseFile("json")).bytes.toString("utf8")) as Backup["responses"];
  }
  //#endregion 💾️Files

  /** 📊️ Switches the results view from the keyboard, which works even where window chrome lies over the button. */
  async view(name: "summary" | "table" | "single"): Promise<void> {
    await this.closePanels();
    const button = this.node(`forms-responses.view-${name}`);
    await button.focus();
    await button.press("Enter");
  }
  /** 🫳️ Softly requires what a pointer needs: the middle of the control is the control. */
  async expectClickable(control: Locator): Promise<void> {
    await expect.soft.poll(() => control.evaluate(element => { const box = element.getBoundingClientRect(); return element.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2)); }), { message: "nothing lies over the control", timeout: 3_000 }).toBe(true);
  }
  //#region ✍️Answering
  get respondent(): Locator { return this.node("forms-try"); }
  async press(button: "start" | "next" | "back" | "submit" | "respond-again"): Promise<void> {
    await this.closePanels();
    await this.node(`forms-try.${button}`).click();
  }
  async settle(): Promise<void> {
    await this.page.waitForTimeout(Number(process.env.FORMS_JOURNEY_SETTLE_MS ?? 0));
  }
  answer(question: string): Locator { return this.textbox(`forms-try.${question}.input`); }
  async write(question: string, value: string): Promise<void> {
    await this.closePanels();
    await this.type(`forms-try.${question}.input`, value);
    await expect(this.answer(question)).toHaveValue(value);
    await this.page.waitForTimeout(Number(process.env.FORMS_JOURNEY_SETTLE_MS ?? 0));
  }
  choice(question: string, name: string): Locator {
    return this.node(`forms-try.${question}.select`).getByRole("radio").filter({ hasText: new RegExp(`^\\s*${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s*$`) });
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
  /** 📱️ The form fits the width and every control of it is large enough to touch. */
  async expectTouchable(minimum: number): Promise<void> {
    const found = await this.respondent.evaluate((form, size) => {
      const controls = 'button, input:not([type="hidden"]), select, textarea, [role="radio"], [role="checkbox"], [role="switch"], [role="combobox"], [role="slider"]';
      const square = 'button, [role="radio"], [role="checkbox"], [role="switch"]';
      const small = [...form.querySelectorAll<HTMLElement>(controls)].flatMap(element => {
        const box = element.getBoundingClientRect();
        if (box.width <= 1 || box.height <= 1 || element.closest('[aria-hidden="true"]')) return [];
        return box.height < size - 0.5 || element.matches(square) && box.width < size - 0.5 ? [`${element.tagName} ${element.getAttribute("aria-label") ?? element.textContent} ${box.width}x${box.height}`] : [];
      });
      const root = document.documentElement;
      return { small, sideways: Math.max(root.scrollWidth - root.clientWidth, form.scrollWidth - form.clientWidth, Math.round(form.getBoundingClientRect().right - root.clientWidth)) };
    }, minimum);
    expect(found.small, "targets below the minimum").toEqual([]);
    expect(found.sideways, "sideways scroll").toBeLessThanOrEqual(0);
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

