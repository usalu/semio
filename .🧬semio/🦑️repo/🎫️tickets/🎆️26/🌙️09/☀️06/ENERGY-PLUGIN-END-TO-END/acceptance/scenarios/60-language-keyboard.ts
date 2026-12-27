import {panel, shows, tabs, type Context, type Scenario} from "../lib.ts";
import menuPanel from "../menu-panel.json";

const language = async (context: Context, name: RegExp): Promise<boolean> => {
  const select = context.page.locator('[role="combobox"][id="framework.settings.language"]').first();
  if (!await select.count()) await tabs(context, "framework.category.settings", "framework.settings", "framework.settings.general");
  if (!await select.click({timeout: 8000}).then(() => true, () => false)) return false;
  return context.page.getByRole("option", {name}).first().click({timeout: 5000}).then(() => true, () => false);
};

export const scenario: Scenario = {id: "language", title: "German, English and keyboard use", async run(context) {
  if (context.check("switch to German", await language(context, /deutsch|german/iu))) {
    context.check("German shown", await shows(context, /\bDatei\b/u));
    context.check("the document language is German", await context.page.locator("html").getAttribute("lang") === "de");
    await context.shot("german");
    context.check("switch to English", await language(context, /english|englisch/iu) && await shows(context, /\bFile\b/u));
    context.check("the document language is English", await context.page.locator("html").getAttribute("lang") === "en");
  }
  await panel(context, menuPanel.panel as "artifact");
  const menuButton = context.page.locator(menuPanel.menuButton).first();
  const clicked = await menuButton.click({timeout: 8000}).then(() => true, () => false);
  context.check("menu remains clickable with artifact panel open", clicked && await context.page.getByRole(menuPanel.popupRole).count() > 0);
  await context.page.keyboard.press("Escape");
  const rail = await context.page.evaluate(() => {
    const row = document.querySelector<HTMLElement>('[data-slot="navbar-band"] > [data-shared-border-group]');
    if (!row) return false;
    const probe = document.createElement("div");
    probe.style.cssText = "flex:none;width:3000px;height:1px";
    row.append(probe);
    row.scrollLeft = row.scrollWidth;
    const scrolls = row.scrollWidth > row.clientWidth && row.scrollLeft > 0;
    probe.remove();
    row.scrollLeft = 0;
    return scrolls;
  });
  context.check("navbar edge controls can scroll when crowded", rail);
  await context.page.keyboard.press("Escape");
  const focused = () => context.page.evaluate(() => {
    const element = document.activeElement as HTMLElement | null;
    if (!element || element === document.body) return null;
    const label = element.getAttribute("aria-label") || (element.getAttribute("aria-labelledby") && document.getElementById(element.getAttribute("aria-labelledby")!)?.textContent) || (element as HTMLInputElement).labels?.[0]?.textContent || element.textContent || element.getAttribute("title") || "";
    return {id: element.id, tag: element.tagName, role: element.getAttribute("role"), label: label.trim().slice(0, 60)};
  });
  await context.page.keyboard.press("F10");
  const bar = await focused();
  context.check("F10 enters the menu bar", bar?.id.startsWith("ui.menuBar."), JSON.stringify(bar));
  await context.page.keyboard.press("ArrowRight");
  context.check("arrow moves between menus", (await focused())?.id !== bar?.id);
  await context.page.keyboard.press("Enter");
  context.check("Enter opens a menu", await context.page.getByRole("menu").count() > 0);
  await context.page.keyboard.press("Escape");
  const seen = new Set<string>(), unnamed: string[] = [];
  for (let step = 0; step < 30; step++) {
    await context.page.keyboard.press("Tab");
    const at = await focused();
    if (!at) continue;
    seen.add(at.id || at.tag + at.label);
    if (!at.label && at.tag !== "CANVAS") unnamed.push(at.id || at.tag);
  }
  context.check("Tab walks the controls", seen.size > 8, `${seen.size} distinct stops`);
  context.check("every stop has a name", !unnamed.length, unnamed.slice(0, 10).join(", "));
}};
