import {expect, spyOn, test} from "bun:test";
import * as fs from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {sha256} from "@noble/hashes/sha2.js";
import scenarios from "./🧫️fixtures/site-validator-bounds.json";
import schema from "./🧫️fixtures/site-validator-bounds.schema.json";
import {staticSiteFindings} from "../🟦️.ts";

const readFile = fs.readFileSync;
const observed = new Map<string, number>();

const limit = {fileBytes: 4096, siteBytes: 131072};
const foreignHost = "other.example";
const output = process.env.SEMIO_PAGES_TEST_TMP ?? tmpdir();
const digest = (text: string) => Buffer.from(sha256(new TextEncoder().encode(text))).toString("hex").slice(0, 16);

test("oversized release text and metadata are refused without reading their content", () => {
  const ajv = new Ajv();
  expect(ajv.validate(schema, scenarios)).toBe(true);
  fs.mkdirSync(output, {recursive: true});
  const readSpy = spyOn(fs, "readFileSync").mockImplementation((path: Parameters<typeof readFile>[0], ...options: unknown[]) => {
    if (typeof path === "string") observed.set(path, (observed.get(path) ?? 0) + 1);
    return Reflect.apply(readFile, undefined, [path, ...options]);
  });
  try {
    for (const {file, size, oversized, label} of scenarios) {
      const site = fs.mkdtempSync(join(output, "size-"));
      try {
        const entry = "export {};";
        const tree = "🧶️bundles." + digest("🧶️bundles/app.js\0" + digest(entry));
        fs.mkdirSync(join(site, tree));
        fs.writeFileSync(join(site, tree, "app.js"), entry);
        const html = `<script>const entry = () => import("/${tree}/app.js");</script>`;
        const defaults: Record<string, string> = {
          "index.html": html, "404.html": html, ".nojekyll": "", CNAME: "site.example\n",
          "storage-worker.js": "self.addEventListener('fetch', () => {});",
          "release.json": JSON.stringify({trees: [`/${tree}/`], large: {}}),
        };
        for (const [name, content] of Object.entries(defaults)) fs.writeFileSync(join(site, name), content);
        const path = join(site, file);
        const source = defaults[file] ?? `// https://${foreignHost}/asset\n`;
        fs.writeFileSync(path, source + " ".repeat(size - Buffer.byteLength(source)));
        observed.clear();
        expect(size >= limit.fileBytes, label).toBe(oversized);
        const findings = staticSiteFindings(site, limit, [foreignHost]);
        if (oversized) {
          expect(findings, label).toContain(`${file} is ${size} bytes, at or above ${limit.fileBytes}`);
          expect(observed.get(path) ?? 0, label).toBe(0);
        } else {
          expect(findings, label).toContain(`${file} refers to ${foreignHost}`);
          expect(observed.get(path) ?? 0, label).toBeGreaterThan(0);
        }
      } finally { fs.rmSync(site, {recursive: true, force: true}); }
    }
  } finally { readSpy.mockRestore(); }
});
