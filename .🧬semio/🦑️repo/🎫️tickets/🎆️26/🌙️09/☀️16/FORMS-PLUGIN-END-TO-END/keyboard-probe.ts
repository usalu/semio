import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const root = join(import.meta.dirname, "../../../../../../..");
const suite = join(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys");
const { chromium } = createRequire(Bun.resolveSync("@playwright/test", join(suite, "🧰️driver")))("playwright");
const { Forms, backup } = await import(join(suite, "🧰️driver/🟦️.ts"));
const [origin, scenario, pause = "1500"] = process.argv.slice(2);
const browser = await chromium.launch();
const page = await browser.newPage({ baseURL: origin, locale: "en-US", viewport: { width: 1280, height: 720 } });
page.setDefaultTimeout(20_000);
const logs: string[] = [];
page.on("console", (message: any) => logs.push(`${message.type()} ${message.text().slice(0, 300)}`));
const forms = new Forms(page, "en", { annotations: [] });
await page.addInitScript(() => {
  const describe = (e: any) => `${e?.tagName}#${(e?.getAttribute?.("data-ui-node-key") ?? e?.id ?? "").slice(-60)} ${e?.getAttribute?.("aria-label") ?? ""}`;
  for (const type of ["keydown", "keyup", "click", "change", "focusin", "focusout"]) addEventListener(type, (event: any) => setTimeout(() => console.log(`EV ${type} ${event.key ?? ""} prevented=${event.defaultPrevented} ${describe(event.target)}`)), true);
});
await page.goto(`${origin}/`, { waitUntil: "domcontentloaded" });
await (forms as any).ready();
const title = "Probe";
const node = (key: string) => forms.node(key);
const options = Array.from({ length: 31 }, (_, index) => ({ value: `topic-${index + 1}`, label: `Topic ${index + 1}` }));
const references = (await import(join(root, "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering/🔣️references.json"), { with: { type: "json" } })).default.cases;
const long = [["ascii-long-a", "Blue"], ["ascii-long-b", "Green"]].map(([id, label]) => ({ value: references.find((entry: any) => entry.label === id).value, label }));
const blocks = scenario === "page" || scenario === "poll"
  ? [{ id: "topics", kind: "multi", label: title, options, default: options.slice(0, 30).map(option => option.value) }]
  : scenario === "sign" || scenario === "drawn"
    ? [{ id: "sign", kind: "signature", label: "Sign" }]
    : [{ id: "color", kind: "single", label: "One", options: long }, { id: "colors", kind: "multi", label: "Several", options: long }];
await forms.restore(backup("probe", title, { steps: [{ id: "page", title, blocks }] }));
await forms.mode("fill");
await page.waitForTimeout(2000);
logs.length = 0;
const state = () => page.evaluate(() => `active=${document.activeElement?.tagName} ${document.activeElement?.getAttribute("data-ui-node-key") ?? document.activeElement?.getAttribute("aria-label")} checked=${[...document.querySelectorAll('input[type=checkbox]')].map((e: any) => +e.checked).join("").slice(0, 60)}`);
const act = async (name: string, work: () => Promise<unknown>) => { logs.push(`--- ${name}`); await work(); await page.waitForTimeout(Number(pause)); logs.push(await state()); };
try {
  if (scenario === "poll") {
    await forms.type("forms-try.topics.filter", "Topic");
    await node("forms-try.topics.later").focus();
    await node("forms-try.topics.later").press("Enter");
    const begin = Date.now();
    for (let turn = 0; turn < 30; turn++) { await page.waitForTimeout(500); logs.push(`t=${Date.now() - begin} range ${await node("forms-try.topics.range").textContent()} ${(await page.locator("[data-semio-transient-notice]").allInnerTexts()).join(" ").replaceAll("\n", " ")}`); }
  } else if (scenario === "page") {
    await act("type filter", () => forms.type("forms-try.topics.filter", "Topic"));
    await act("focus later", () => node("forms-try.topics.later").focus());
    await act("enter", () => node("forms-try.topics.later").press("Enter"));
    logs.push("range " + await node("forms-try.topics.range").textContent());
    await act("enter again", () => page.keyboard.press("Enter"));
    logs.push("range " + await node("forms-try.topics.range").textContent());
    await act("click", () => node("forms-try.topics.later").click());
    logs.push("range " + await node("forms-try.topics.range").textContent());
  } else if (scenario === "sign") {
    const box = forms.respondent.getByRole("textbox").first();
    await act("tabTo", () => forms.tabTo(box));
    await act("type", () => page.keyboard.type("Ada"));
    await act("enter", () => page.keyboard.press("Enter"));
    logs.push((await forms.respondent.innerText()).replaceAll("\n", " | "));
    await act("tab", () => page.keyboard.press("Tab"));
    logs.push((await forms.respondent.innerText()).replaceAll("\n", " | "));
  } else if (scenario === "drawn") {
    const pad = forms.respondent.getByRole("group", { name: "Sign", exact: true });
    const surface = pad.getByRole("img");
    const area = (await surface.boundingBox())!;
    await page.mouse.move(area.x + area.width * 0.2, area.y + area.height * 0.5);
    await page.mouse.down();
    await page.mouse.move(area.x + area.width * 0.6, area.y + area.height * 0.3, { steps: 8 });
    await page.mouse.up();
    await page.waitForTimeout(Number(pause));
    await act("clear", () => pad.getByRole("button", { name: "Clear signature", exact: true }).click());
    await act("tabTo", () => forms.tabTo(pad.getByRole("textbox", { name: "Type your name to sign" })));
    await act("type", () => page.keyboard.type("Ada"));
    await act("enter", () => page.keyboard.press("Enter"));
    logs.push((await forms.respondent.innerText()).replaceAll("\n", " | "));
  } else {
    await act("choose", () => forms.choose(node("forms-try.color.select"), "Green"));
    for (const name of ["Blue", "Green"]) {
      const box = forms.respondent.getByRole("checkbox", { name, exact: true });
      await act(`focus ${name}`, () => box.focus());
      await act(`space ${name}`, () => box.press("Space"));
    }
    await act("space again", () => page.keyboard.press("Space"));
    await act("click Blue", () => forms.respondent.getByRole("checkbox", { name: "Blue", exact: true }).click());
  }
  await page.waitForTimeout(8000);
  logs.push("--- settled", await state());
  logs.push(JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('input[type=checkbox]')].slice(-2).map(input => { const chain: string[] = []; for (let at: Element | null = input; at && chain.length < 5; at = at.parentElement) chain.push(at.tagName + " " + at.getAttribute("data-ui-node-key") + " " + at.id.slice(-50) + " " + at.getAttribute("role")); return chain; }))));
  if (scenario === "page") logs.push((await node("forms-try.topics.range").textContent()) ?? "");
  logs.push(...(await page.locator("[data-semio-transient-notice]").allInnerTexts()));
} catch (error) { logs.push(String(error).slice(0, 600)); }
console.log(logs.join("\n"));
await browser.close();
