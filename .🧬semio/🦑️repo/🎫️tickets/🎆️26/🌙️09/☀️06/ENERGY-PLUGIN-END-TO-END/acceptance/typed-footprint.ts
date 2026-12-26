/** 📐️ Exercises the model window's staged typed footprint actions on a Pages export. */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {until} from "./lib.ts";
import {action, closeEditingPanels, control, families, host, listed, pick, preview} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
try {
  const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
  const failures = {count: 0};
  const context = siteContext(page, url + "?plugin=energy", work!, "typed-footprint", failures);
  const requireCheck = (label: string, value: unknown, detail?: string) => {
    if (!context.check(label, value, detail)) throw new Error(label);
  };
  await page.goto(context.url, {waitUntil: "domcontentloaded"});
  const model = host(context);
  const mounted = await model.waitFor({state: "visible", timeout: 40_000}).then(() => true, () => false);
  requireCheck("model mounted", mounted, JSON.stringify({errors: context.errors, page: (await page.locator("body").innerText({timeout: 2000}).catch(() => "")).slice(0, 300)}));
  requireCheck("example opened", await until(async () => !(await page.locator("body").innerText({timeout: 2000})).includes("Opening example Demo"), 25_000, 250));
  const family = (key: string) => families().find(entry => entry.family === key)!;
  const zones = () => listed(context, family("zones"));
  const surfaces = () => listed(context, family("surfaces"));
  const initialZones = await zones(), initialSurfaces = new Set((await surfaces()).map(row => row.key));
  const arm = async () => {
    requireCheck("editing panels closed", await closeEditingPanels(context));
    await model.evaluate((element: HTMLElement) => {element.tabIndex = -1; element.focus();});
    await page.keyboard.press("z");
    await until(async () => model.evaluate((element: HTMLElement) => element.closest('[data-slot="window"]')?.textContent?.includes("footprint")), 6000, 150);
  };
  const addCorner = async (x: string, y: string) => {
    const entered = await action(context, "gesture-point", {x, y});
    const state = entered ? undefined : await page.locator('[data-slot="window-action-pane"] [id*="gesture"]').evaluateAll((nodes: Element[]) =>
      nodes.map(node => ({id: node.id, disabled: node.matches(":disabled"), visible: node.getClientRects().length > 0, text: node.textContent?.trim().slice(0, 80)})));
    if (!entered) await context.shot("missing-corner-action");
    requireCheck(`enter corner ${x},${y}`, entered, JSON.stringify(state));
    requireCheck(`preview corner ${x},${y}`, await until(async () => (await preview(context)).some(mark =>
      mark.kind === "point" && mark.position && Math.abs(mark.position[0] - Number(x)) < 0.01 && Math.abs(mark.position[1] - Number(y)) < 0.01,
    ), 8000, 150));
  };
  await arm();
  requireCheck("set drawing height", await action(context, "set-draw-height", {height: "4"}));
  for (const [x, y] of [["30", "0"], ["32", "0"], ["32", "2"]]) await addCorner(x!, y!);
  requireCheck("finish footprint", await action(context, "gesture-commit"));
  requireCheck("zone created", await until(async () => (await zones()).length === initialZones.length + 1, 15000, 200));
  const roof = await until(async () => (await surfaces()).find(row => !initialSurfaces.has(row.key) && /roof/iu.test(row.text)), 15000, 200);
  requireCheck("roof selected", roof && await pick(context, roof.value!.key));
  const field = await control(context, "surface.vertices.input");
  const vertices = field ? (await field.inputValue()).split(";").map((point: string) => point.split(",").map(Number)) : [];
  requireCheck("roof is four metres above the floor", vertices.length === 3 && vertices.every((point: number[]) => point.length === 3 && Math.abs(point[2]! - 4) < 0.01), JSON.stringify(vertices));
  await arm();
  await addCorner("40", "0");
  requireCheck("cancel footprint", await action(context, "gesture-cancel"));
  requireCheck("cancel clears the point", await until(async () => !(await preview(context)).some(mark =>
    mark.kind === "point" && mark.position && Math.abs(mark.position[0] - 40) < 0.01,
  ), 8000, 150));
  requireCheck("cancel adds no zone", (await zones()).length === initialZones.length + 1);
  await arm();
  for (const [x, y] of [["30", "6"], ["32", "8"], ["32", "6"], ["30", "8"]]) await addCorner(x!, y!);
  const invalidPreview = (await preview(context)).map(mark => mark.tone);
  requireCheck("submit crossing footprint", await action(context, "gesture-commit"));
  const messages = () => page.locator('[data-slot="window-result-announcement"], [role="alert"], [role="status"]').evaluateAll((nodes: Element[]) =>
    [...new Set(nodes.map(node => node.textContent?.trim()).filter(Boolean))].slice(0, 20));
  const rejected = await until(async () => (await messages()).some(message => /crosses or touches itself/u.test(message!)), 8000, 150);
  const diagnostic = rejected ? undefined : JSON.stringify({previewTones: [...new Set(invalidPreview)], notices: await messages()});
  requireCheck("crossing footprint adds no zone", (await zones()).length === initialZones.length + 1);
  requireCheck("crossing footprint explains the refusal", rejected, diagnostic);
  requireCheck("no browser errors", context.errors.length === 0, JSON.stringify(context.errors));
} finally {
  await browser.close();
  server.close();
}
