import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { SourceTextModule } from "node:vm";
import { getByRole } from "@testing-library/dom";
import { JSDOM, VirtualConsole } from "jsdom";

const root = resolve(process.argv[2]);
const language = process.argv[3] ?? "de-DE";
const locale = language.split("-")[0] === "en" ? "en" : "de";
const copy = { en: { unavailable: "This editor is not available in this trial.", sides: "Number of sides", height: "Column height" }, de: { unavailable: "Dieser Editor ist in dieser Testversion nicht verfügbar.", sides: "Seitenanzahl", height: "Säulenhöhe" } }[locale];
const host = new URL(process.argv[4] ?? "/", "https://procedural.semio-tech.com");
const relativePath = (url) => {
  assert.equal(url.origin, host.origin);
  assert(url.pathname.startsWith(host.pathname), `Resource escaped the mounted path: ${url}`);
  return decodeURIComponent(url.pathname.slice(host.pathname.length));
};
const listingFile = "🔣️site.json";
const text = await readFile(join(root, listingFile), "utf8");
const listing = JSON.parse(text);
assert(listing.trial && Object.values(listing.availability).every((available) => !available));
const paths = new Set([listingFile, ...listing.files.map(({ path }) => path)]);
const requested = [], errors = [];
const virtualConsole = new VirtualConsole();
virtualConsole.on("jsdomError", (error) => errors.push(error.message));
const dom = new JSDOM(await readFile(join(root, "index.html"), "utf8"), {
  url: host.href,
  runScripts: "outside-only",
  pretendToBeVisual: true,
  virtualConsole,
  beforeParse(window) {
    Object.defineProperty(window.navigator, "languages", { value: [language] });
    Object.assign(window, { AbortSignal, TextEncoder, TextDecoder, Response });
    window.fetch = async (url) => {
      const request = new URL(url, host);
      const file = relativePath(request);
      assert(paths.has(file), `Unexpected resource ${file}`);
      requested.push(file);
      return new Response(await readFile(join(root, file)));
    };
  },
});
const { document, Event, HTMLInputElement } = dom.window;
const body = document.querySelector("main");
const until = async (matches) => {
  for (let attempt = 0; attempt < 100; attempt++) {
    if (matches()) return;
    await delay(20);
  }
  throw new Error(`The app did not reach the expected DOM state: ${document.body.textContent.slice(0, 1000)}`);
};

try {
  assert(body || document.querySelector("#root"));
  const entryUrl = new URL(document.querySelector('script[type="module"][src]').src);
  const entry = relativePath(entryUrl);
  assert(paths.has(entry));
  const program = new SourceTextModule(await readFile(join(root, entry), "utf8"), {
    context: dom.getInternalVMContext(),
    identifier: entryUrl.href,
    initializeImportMeta(meta) { meta.url = entryUrl.href; },
  });
  await program.link((specifier) => { throw Error(`Unexpected module dependency ${specifier}`); });
  await program.evaluate();
  if (language === "fr-FR") {
    let chooseGerman;
    await until(() => {
      try { chooseGerman = getByRole(document.body, "radio", { name: "Deutsch" }); return true; }
      catch { return false; }
    });
    assert.equal(document.querySelectorAll('input[type="range"]').length, 0);
    chooseGerman.click();
  }
  await until(() => document.querySelectorAll('input[type="range"]').length >= 4 && !document.querySelector('a[href="#/generation2d"]') && document.body.textContent.includes(copy.unavailable));
  assert.equal(document.documentElement.lang, locale);
  const width = document.querySelector('input[type="range"]');
  const rectangle = document.querySelector('svg[role="img"] rect[fill="none"]');
  assert.equal(width.value, "30");
  const initialScale = Number(rectangle.getAttribute("width")) / Number(width.value);
  assert(initialScale > 0);
  const set = (input, value) => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(input, value);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  };
  set(width, "34");
  await until(() => Number(rectangle.getAttribute("width")) === Number(width.value) * initialScale);
  const range = (name) => [...document.querySelectorAll('input[type="range"]')].find((input) => input.labels[0].textContent.includes(name));
  const column = [...document.querySelectorAll('svg[role="img"]')].find((svg) => svg.querySelector("polygon"));
  const sides = () => column.querySelector("polygon:last-child").getAttribute("points").split(" ").length;
  assert.equal(sides(), 6);
  set(range(copy.sides), "7");
  await until(() => sides() === 7);
  set(range(copy.height), "0");
  await until(() => column.querySelectorAll("polygon").length === 1);
  dom.window.location.hash = "/generation2d";
  await until(() => document.querySelectorAll('input[type="range"]').length === 0 && document.body.textContent.includes(copy.unavailable));
  assert.deepEqual(errors, []);
  assert(!requested.some((file) => file.endsWith(".wasm")));
  console.log(JSON.stringify({ build: listing.build, mount: host.pathname, language: document.documentElement.lang, prompted: language === "fr-FR", editedWidth: width.value, columnSides: sides(), flatFaces: column.querySelectorAll("polygon").length, editorUnavailable: true, requested }));
} finally {
  dom.window.close();
}
