import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { JSDOM } from "jsdom";
import { afterEach, expect, it } from "vitest";
import { stageVolleyballRelease } from "../../🚀️deploy/🟦️.ts";

const generated = resolve(import.meta.dirname, "../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION/🗑️generated");
let root = "";
function fixture(): { source: string; output: string } {
  mkdirSync(generated, { recursive: true });
  root = mkdtempSync(join(generated, "release-"));
  const source = join(root, "source"), output = join(root, "output");
  mkdirSync(join(source, "assets"), { recursive: true });
  mkdirSync(output);
  const html = '<!doctype html><html><head><link rel="canonical" href="https://volleyball.semio-tech.com/"><link rel="manifest" href="/manifest.webmanifest"><link rel="stylesheet" href="/assets/site.css"><script type="module" src="/assets/site.js"></script></head><body><div id="root"></div></body></html>';
  for (const [name, value] of Object.entries({ "index.html": html, "404.html": html, CNAME: "volleyball.semio-tech.com\n", "robots.txt": "User-agent: *", "sitemap.xml": "<urlset/>", "favicon.svg": "<svg/>", "icon.svg": "<svg/>", "_headers": "/", "manifest.webmanifest": JSON.stringify({ start_url: "/", icons: [{ src: "/icon.svg" }] }), ".semio-artifact.json": "private", "assets/site.css": "body{}", "assets/site.js": "export {}" })) writeFileSync(join(source, name), value);
  writeFileSync(join(output, "old"), "usable");
  return { source, output };
}
afterEach(() => { if (root) rmSync(root, { recursive: true, force: true }); });
it("exports complete public files and excludes custody metadata", () => {
  const { source, output } = fixture();
  stageVolleyballRelease(source, output);
  const document = new JSDOM(readFileSync(join(output, "index.html"), "utf8")).window.document;
  expect(document.querySelector('link[rel=canonical]')?.getAttribute("href")).toBe("https://volleyball.semio-tech.com/");
  expect(readFileSync(join(output, "assets/site.js"), "utf8")).toBe("export {}");
  expect(() => readFileSync(join(output, ".semio-artifact.json"))).toThrow();
  expect(() => readFileSync(join(output, "old"))).toThrow();
});
it.each(["CNAME", "assets/site.js", "index.html"]) ("preserves the previous export when %s is invalid", (name) => {
  const { source, output } = fixture();
  if (name === "CNAME") writeFileSync(join(source, name), "wrong.example");
  else rmSync(join(source, name));
  expect(() => stageVolleyballRelease(source, output)).toThrow();
  expect(readFileSync(join(output, "old"), "utf8")).toBe("usable");
});

it("preserves the prior export on cancellation", () => {
  const { source, output } = fixture();
  const controller = new AbortController();
  controller.abort();
  expect(() => stageVolleyballRelease(source, output, controller.signal)).toThrow();
  expect(readFileSync(join(output, "old"), "utf8")).toBe("usable");
});

it.each([
  ["/assets/site.js", 'script[type="module"]', "src"],
  ["/assets/site.css", 'link[rel="stylesheet"]', "href"],
])("rejects a remote replacement for %s", (path, selector, attribute) => {
  const { source, output } = fixture();
  const remote = `https://assets.example${path}`;
  const html = readFileSync(join(source, "index.html"), "utf8").replace(path, remote);
  const document = new JSDOM(html).window.document;
  expect(new URL(document.querySelector(selector)!.getAttribute(attribute)!).origin).toBe("https://assets.example");
  for (const name of ["index.html", "404.html"]) writeFileSync(join(source, name), html);
  expect(() => stageVolleyballRelease(source, output)).toThrow(`Not a local reference: ${remote}`);
  expect(readFileSync(join(output, "old"), "utf8")).toBe("usable");
});

it("resolves encoded relative icon references", () => {
  const { source, output } = fixture();
  writeFileSync(join(source, "🏐.svg"), "<svg/>");
  const html = readFileSync(join(source, "index.html"), "utf8").replace("</head>", '<link rel="icon" href="./%F0%9F%8F%90.svg"></head>');
  writeFileSync(join(source, "index.html"), html);
  writeFileSync(join(source, "404.html"), html);
  stageVolleyballRelease(source, output);
  expect(readFileSync(join(output, "🏐.svg"), "utf8")).toBe("<svg/>");
});
