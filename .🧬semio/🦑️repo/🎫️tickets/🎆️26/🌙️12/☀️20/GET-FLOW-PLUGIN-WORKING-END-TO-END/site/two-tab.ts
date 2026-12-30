/** 🪟️ Exercises one stored Flow document through an editor and its same-origin follower. */
import { expect } from "@playwright/test";
import type { BrowserContext, Locator, Page } from "playwright";
import fixture from "./two-tab.json" with { type: "json" };

type Language = "en" | "de";
type Snapshot = { widgets: { id: string }[] };
type FlowPort = { page: Page; graph: Locator; open(origin: URL, waitForWidgets?: boolean): Promise<void>; command(title: string, command: string): Promise<void>; insert(query: string): Promise<string>; snapshot(): Promise<Snapshot> };
type Command = { id: string; label: Record<Language, string> };
type Words = { newCommand: { commandId: string; label: Record<Language, string> }; rename: Command; recent: Command; dialogTitle: Record<Language, string>; newName: Record<Language, string>; slider: string };

/** 👁️ Reads the NodeGraph snapshot without assuming its surface is editable. */
async function ids(surface: Locator): Promise<string[]> {
  const raw = await surface.getAttribute("data-host-snapshot-json");
  if (raw === null) throw new Error("Flow surface did not publish its graph snapshot");
  return (JSON.parse(raw) as Snapshot).widgets.map(row => row.id).sort();
}

/** 🔒️ Fails if either visible graph changes during the read-only observation window. */
async function stable(writer: Locator, viewer: Locator, before: readonly string[]): Promise<void> {
  const until = Date.now() + fixture.timeouts.negativeMs;
  do {
    expect(await ids(writer)).toEqual(before);
    expect(await ids(viewer)).toEqual(before);
    await writer.page().waitForTimeout(100);
  } while (Date.now() < until);
}

/** 🧭️ Uses the existing Flow interactions, one shared browser context and one saved document identity. */
export async function runTwoTabDiagnosticV1(request: Readonly<{ context: BrowserContext; origin: URL; language: Language; writer: FlowPort; flowFor(page: Page): FlowPort; observe(page: Page): void; words: Words; takeover: boolean }>): Promise<Readonly<{ documentId: string; nodes: readonly string[]; takeoverNode?: string }>> {
  const { context, language, writer, words } = request;
  const firstVisit = new URL(request.origin); firstVisit.searchParams.delete("example");
  await writer.open(firstVisit, false);
  await writer.command(words.newCommand.label[language], words.newCommand.commandId);
  await expect.poll(async () => (await writer.snapshot()).widgets.length, { timeout: fixture.timeouts.openMs }).toBe(0);
  const first = await writer.insert("slider");
  await expect(writer.page.locator(`[data-semio-save-state="${fixture.states.saved}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });
  const name = `Two-tab ${language} ${Date.now()}`;
  await writer.command(words.rename.label[language], words.rename.id);
  const dialog = writer.page.getByRole("dialog", { name: words.dialogTitle[language], exact: true });
  const nameField = dialog.getByRole("textbox", { name: words.newName[language], exact: true });
  await nameField.fill(name); await nameField.press("Enter");
  const kept = dialog.getByRole("button", { name: new RegExp(`^${name}(?:\\s|$)`) });
  await expect(kept).toBeVisible({ timeout: fixture.timeouts.openMs });
  const documentId = await kept.getAttribute("data-document-open");
  if (!documentId) throw new Error("Saved document has no library identity");
  await writer.page.keyboard.press("Escape");
  await expect(writer.page.locator(`[data-semio-save-state="${fixture.states.saved}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });

  const page = await context.newPage(); request.observe(page);
  await page.goto(firstVisit.href, { waitUntil: "domcontentloaded", timeout: fixture.timeouts.openMs });
  const viewer = page.locator(`[data-surface-id="${fixture.surfaces.viewer}"][data-host-snapshot-json]`).first();
  const editor = page.locator(`[data-surface-id="${fixture.surfaces.editor}"][data-host-snapshot-json]`).first();
  const library = page.locator("[data-semio-document-library]").first();
  await expect.poll(async () => (await library.isVisible()) || (await viewer.isVisible()) || (await editor.isVisible()), { timeout: fixture.timeouts.openMs }).toBe(true);
  if (await library.isVisible()) {
    const row = library.locator("[data-semio-document-id]").filter({ hasText: name });
    await expect(row).toHaveAttribute("data-semio-document-id", documentId, { timeout: fixture.timeouts.openMs });
    await row.locator('[data-semio-action="open"]').click();
  } else {
    const second = request.flowFor(page);
    await second.command(words.recent.label[language], words.recent.id);
    const recent = page.getByRole("dialog", { name: words.dialogTitle[language], exact: true });
    const selected = recent.getByRole("button", { name: new RegExp(`^${name}(?:\\s|$)`) });
    await expect(selected).toHaveAttribute("data-document-open", documentId, { timeout: fixture.timeouts.openMs });
    if (await selected.getAttribute("aria-current") === "true") await page.keyboard.press("Escape"); else await selected.click();
  }
  await expect(viewer).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect(page.locator(`[data-semio-save-state="${fixture.states.follower}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect(page.getByRole("button", { name: fixture.takeover[language], exact: true })).toBeVisible();
  await expect.poll(() => ids(viewer), { timeout: fixture.timeouts.followMs }).toContain(first);

  const secondNode = await writer.insert("slider");
  await expect(writer.page.locator(`[data-semio-save-state="${fixture.states.saved}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect.poll(() => ids(viewer), { timeout: fixture.timeouts.followMs }).toContain(secondNode);
  const before = await ids(writer.graph);
  expect(await ids(viewer)).toEqual(before);
  await viewer.focus(); await expect(viewer).toBeFocused(); await viewer.press("f");
  const search = viewer.getByRole("textbox").first();
  if (await search.isVisible()) { await search.fill(words.slider); await search.press("Enter"); } else await viewer.press("Enter");
  await stable(writer.graph, viewer, before);

  if (!request.takeover) return { documentId, nodes: [first, secondNode] };
  await page.getByRole("button", { name: fixture.takeover[language], exact: true }).click();
  await expect(editor).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect(writer.page.locator(`[data-semio-save-state="${fixture.states.follower}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect.poll(() => ids(editor), { timeout: fixture.timeouts.followMs }).toEqual(before);
  const formerWriter = writer.page.locator(`[data-surface-id="${fixture.surfaces.viewer}"][data-host-snapshot-json]`).first();
  await expect.poll(() => ids(formerWriter), { timeout: fixture.timeouts.followMs }).toEqual(before);
  const takeoverNode = await request.flowFor(page).insert("slider");
  await expect(page.locator(`[data-semio-save-state="${fixture.states.saved}"]`)).toBeVisible({ timeout: fixture.timeouts.openMs });
  await expect.poll(() => ids(formerWriter), { timeout: fixture.timeouts.followMs }).toContain(takeoverNode);
  return { documentId, nodes: [first, secondNode], takeoverNode };
}
