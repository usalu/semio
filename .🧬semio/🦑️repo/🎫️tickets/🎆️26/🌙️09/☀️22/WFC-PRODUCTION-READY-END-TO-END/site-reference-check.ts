import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import cases from "./site-reference-cases.json" with { type: "json" };
const { checkReferences } = await loadProductFunctionsV1(new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts", import.meta.url), ["checkReferences"], {});
const files = new Set(["index.html", "a/index.html", "file.js"]), db = new Database(":memory:");
try {
  for (const row of cases) {
    const document = new JSDOM(row.html).window.document, element = document.querySelector("link,script")!;
    const canonical = element.localName === "link" && element.getAttribute("rel") === "canonical", raw = element.getAttribute(canonical ? "href" : "src")!, url = new URL(raw, "https://site.invalid/a/index.html");
    let path = decodeURIComponent(url.pathname).slice(1); if (!path || path.endsWith("/")) path += "index.html";
    const exists = (db.query("select exists(select 1 from json_each(?1) where value=?2) ok").get(JSON.stringify([...files]), path) as { ok: number }).ok === 1;
    const oracle = exists && (canonical ? url.protocol === "https:" && !url.username && !url.password : url.origin === "https://site.invalid");
    let accepted = true; try { checkReferences("a/index.html", row.html, files); } catch { accepted = false; }
    assert.equal(oracle, row.expected, row.id); assert.equal(accepted, row.expected, row.id);
  }
  console.log(JSON.stringify({ cases: cases.length, html: "jsdom", membership: "sqlite", result: "passed" }));
} finally { db.close(); }
