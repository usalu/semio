/** 🔍 Reads downloaded STEP and IDML files without using the Layout exporters. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const mime = "application/vnd.adobe.indesign-idml-package";
const idmlNamespace = "http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging";
const text = bytes => new TextDecoder("utf-8", { fatal: true }).decode(bytes);

export function inspectStep(bytes, { frame, story }) {
  const part = text(bytes);
  const envelope = /^\s*ISO-10303-21;\s*HEADER;([\s\S]*?)ENDSEC;\s*DATA;([\s\S]*?)ENDSEC;\s*END-ISO-10303-21;\s*$/.exec(part);
  assert.ok(envelope, "STEP Part 21 envelope");
  assert.match(envelope[1], /FILE_SCHEMA\s*\(\(\s*'AUTOMOTIVE_DESIGN[^']*'/, "STEP AP214 schema");
  const entities = [...envelope[2].matchAll(/^\s*#([0-9]+)\s*=\s*([A-Z][A-Z0-9_]+)\s*\(([^\r\n]*)/gm)];
  const ids = new Set(entities.map(row => row[1]));
  assert.equal(ids.size, entities.length, "STEP instance IDs are unique");
  const paths = entities.filter(row => row[2] === "POLYLINE");
  const annotations = entities.filter(row => row[2] === "TEXT_LITERAL_WITH_EXTENT");
  assert.ok(paths.some(row => row[3].startsWith("'" + frame + "'")), "STEP contains the selected frame geometry");
  assert.ok(annotations.some(row => row[3].includes("'" + story + "'")), "STEP contains the expected text annotation");
  return { bytes: bytes.length, entities: ids.size, polylines: paths.length, annotations: annotations.length };
}

export function inspectIdml(bytes, { document, pages, story }) {
  const { unzipSync } = require("fflate");
  const { JSDOM } = require("jsdom");
  const entries = unzipSync(bytes);
  const entry = name => {
    assert.ok(Object.hasOwn(entries, name), "IDML ZIP is missing " + name);
    return text(entries[name]);
  };
  const xml = name => {
    const { window } = new JSDOM(entry(name), { contentType: "application/xml" });
    try { return window.document.documentElement; }
    finally { window.close(); }
  };
  assert.equal(entry("mimetype"), mime);
  const design = xml("designmap.xml");
  assert.equal(design.localName, "Document");
  assert.equal(design.getAttribute("DOMVersion"), "8.0");
  assert.equal(design.getAttribute("Name"), document);
  assert.equal(xml("META-INF/container.xml").getElementsByTagNameNS("*", "rootfile")[0]?.getAttribute("full-path"), "designmap.xml");
  const references = [...design.children].filter(element => element.namespaceURI === idmlNamespace);
  const visited = new Set();
  const stories = [];
  let pageCount = 0;
  for (const reference of references) {
    const name = reference.getAttribute("src");
    assert.ok(name && !visited.has(name), "IDML design references are unique");
    visited.add(name);
    const part = xml(name);
    assert.equal(part.localName, reference.localName);
    assert.equal(part.namespaceURI, idmlNamespace);
    if (part.localName === "Spread") pageCount += part.getElementsByTagName("Page").length;
    if (part.localName === "Story") stories.push([...part.getElementsByTagName("Content")].map(node => node.textContent).join(""));
  }
  assert.equal(pageCount, pages, "IDML editable page count");
  assert.ok(stories.some(value => value.includes(story)), "IDML contains the expected editable story");
  assert.ok(visited.has("Resources/Styles.xml") && visited.has("Resources/Graphic.xml"), "IDML includes styles and graphics resources");
  return { bytes: bytes.length, pageCount, stories: stories.length, referencedParts: visited.size };
}
