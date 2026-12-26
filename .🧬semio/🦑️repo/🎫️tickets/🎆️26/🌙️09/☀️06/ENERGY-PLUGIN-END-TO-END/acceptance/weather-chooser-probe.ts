import { resolve } from "node:path";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { chromium, args, siteContext } from "./site-context.ts";
import { ready, text } from "./lib.ts";

const browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
page.on("console", message => { if (message.type() === "error" || message.type() === "warning") console.log("CONSOLE", message.type(), message.text()); });
page.on("pageerror", error => console.log("PAGEERROR", String(error)));
const context = siteContext(page, process.env.ENERGY_URL!, resolve(import.meta.dirname, "../🗑️generated/weather-chooser"), "weather-chooser", {count: 0});
await page.goto(context.url);
await ready(context);
await page.getByText("Energy simulation", {exact: true}).first().click({timeout: 10000}).catch(() => {});
await page.waitForTimeout(2000);
console.log("WEATHER", JSON.stringify((await text(context)).split("\n").filter(line => /weather|epw/i.test(line))));
const controls = page.getByRole("button", {name: /Import EPW file/i}).or(page.getByRole("treeitem", {name: /Import EPW file/i}));
console.log("IMPORT_COUNT", await controls.count());
const chooser = page.waitForEvent("filechooser", {timeout: 5000}).catch(() => null);
await controls.first().click({timeout: 5000}).catch(() => {});
const picked = await chooser;
console.log("CHOOSER", Boolean(picked));
if (picked) {
  const source = resolve(import.meta.dirname, "../../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
  const file = resolve(import.meta.dirname, "../🗑️generated/weather-chooser/unique.epw");
  mkdirSync(resolve(file, ".."), {recursive: true});
  writeFileSync(file, readFileSync(source, "utf8").replace("DENVER INTL AP", "Acceptance Station"));
  await picked.setFiles(file);
  await page.waitForTimeout(15000);
  console.log("AFTER", JSON.stringify((await text(context)).split("\n").filter(line => /weather|epw|denver|acceptance|error|fail/i.test(line))));
  console.log("BODY", JSON.stringify((await text(context)).slice(-6000)));
  console.log("CURRENT", page.url());
}
await browser.close();
