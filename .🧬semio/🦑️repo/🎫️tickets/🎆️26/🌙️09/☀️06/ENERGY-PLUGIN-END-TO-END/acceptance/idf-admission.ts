/** 🧱️ Replays malformed and BOM-prefixed EnergyPlus files through browser drag and drop. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {energyModel} from "./files.ts";
import {ready, until} from "./lib.ts";
import {command, families, host, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔀️file-transfer/🧪️tests/🔬️unit/idf-admission.json";

const [site, output, locale = "en-GB"] = process.argv.slice(2);
assert.ok(site && output, "Expected the Pages and generated output directories");
const good = await Bun.file(energyModel("io", "export", "idf", "tests", "1ZoneUncontrolled.idf")).bytes();
const truncated = [...good, ...new TextEncoder().encode(fixture.trailingObject)];
const invalid = [...fixture.invalidUtf8, ...good];
const withSignature = [...fixture.utf8Signature, ...good];
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args});
try {
  const page = await browser.newPage({locale, viewport: {width: 1600, height: 1000}});
  const failed = {count: 0};
  const context = siteContext(page, `${url}?plugin=energy`, resolve(output), "idf-admission", failed);
  const zones = async () => (await listed(context, families().find(entry => entry.family === "zones")!)).map(row => row.text);
  const archives = () => page.evaluate(async () => {
    const listing = await fetch("/semio-documents");
    const dom = new DOMParser().parseFromString(await listing.text(), "text/html");
    const links = [...dom.querySelectorAll<HTMLAnchorElement>('a[href^="/semio-documents/raw?"]')].map(link => link.getAttribute("href")!).sort();
    return Promise.all(links.map(async link => [link, [...new Uint8Array(await (await fetch(link)).arrayBuffer())]] as const));
  });
  const drop = (name: string, bytes: number[]) => host(context).evaluate((target, {name, bytes}) => {
    const box = target.getBoundingClientRect();
    const dataTransfer = new DataTransfer();
    dataTransfer.items.add(new File([Uint8Array.from(bytes)], name, {type: "text/plain"}));
    const options = {bubbles: true, cancelable: true, dataTransfer, clientX: box.left + box.width / 2, clientY: box.top + box.height / 2};
    target.dispatchEvent(new DragEvent("dragover", options));
    const drop = new DragEvent("drop", options);
    target.dispatchEvent(drop);
    return drop.defaultPrevented;
  }, {name, bytes});
  const notice = page.locator("[data-semio-transient-notice]");
  const refused = async (label: string, name: string, bytes: number[], reason: RegExp) => {
    const before = await archives(), original = await zones();
    const previous = await notice.allTextContents();
    context.check(`${label} enters shell import`, await drop(name, bytes));
    const appeared = await until(async () => (await notice.allTextContents()).find(text => !previous.includes(text)), 12_000, 150);
    const message = appeared?.value ?? "";
    context.check(`${label} gives a visible refusal`, message.length > 0, message);
    context.check(`${label} explains the problem`, reason.test(message.replaceAll(name, "")), message);
    context.check(`${label} leaves the exact visible model and saved archive intact`,
      JSON.stringify(await zones()) === JSON.stringify(original) && JSON.stringify(await archives()) === JSON.stringify(before));
  };

  await page.goto(context.url);
  assert.ok(await ready(context));
  assert.ok(await command(context, "draw-zone", {x: "20", y: "0", width: "3", depth: "3", height: "3", name: fixture.originalZone}));
  assert.ok(await until(async () => (await zones()).some(zone => zone.includes(fixture.originalZone)) && (await archives()).length > 0, 20_000, 150));
  await refused("truncated file", "truncated.idf", truncated, /terminat|semicolon|abschließ|Semikolon/iu);
  await refused("invalid encoding", "encoding.idf", invalid, /UTF[- ]?8/iu);
  context.check("UTF-8 BOM file enters shell import", await drop("bom.idf", withSignature));
  context.check("UTF-8 BOM file opens the valid model", await until(async () => (await zones()).some(zone => zone.includes(fixture.importedZone)), 30_000, 250));
  context.check("no browser errors", !context.errors.length, JSON.stringify(context.errors));
  process.exitCode = failed.count ? 1 : 0;
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
