/** 🧪 Verifies the landing page language selection and localized link text. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const html = readFileSync(new URL("../start/index.html", import.meta.url), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const preference = "os.config.ui-preferences";

function landing(languages, stored) {
  const values = new Map([["semio.os.config", JSON.stringify({
    version: 1,
    preferences: { [preference]: JSON.stringify({ version: 1, events: [{ mutation: "setLocale", locale: stored }] }) },
  })]]);
  const attributes = new Map([["aria-pressed", html.match(/data-language="de"[^>]+aria-pressed="([^"]+)"/)[1]]]);
  const heading = { dataset: { en: "Map", de: "Karte" }, textContent: "Map Karte" };
  const button = {
    dataset: { language: "de" },
    setAttribute: (key, value) => attributes.set(key, value),
    addEventListener: (_name, callback) => { button.click = callback; },
  };
  const document = {
    documentElement: { lang: html.match(/<html lang="([^"]*)">/)[1] },
    querySelectorAll: (selector) => ({
      "[data-en]": [heading],
      "[data-alt-en]": [],
      "[data-language]": [button],
    })[selector],
  };
  runInNewContext(script, {
    document,
    navigator: { languages },
    localStorage: { getItem: (key) => values.get(key), setItem: (key, value) => values.set(key, value) },
  });
  return { document, attributes, heading, button, values };
}

test("links have bilingual names before scripts run", () => {
  assert.match(html, /href="\/map\/"[\s\S]*<span lang="en">Map<\/span>[\s\S]*<span lang="de">Karte<\/span>/);
  assert.match(html, /href="\/terrain\/"[\s\S]*<span lang="en">Terrain<\/span>[\s\S]*<span lang="de">Gelände<\/span>/);
});

test("chooses a supported browser language when the stored value is unsupported", () => {
  const { document, heading } = landing(["fr-CH", "de-CH"], "fr");
  assert.equal(document.documentElement.lang, "de");
  assert.equal(heading.textContent, "Karte");
});

test("both languages remain visible without a supported preference until the user chooses", () => {
  const { document, heading, button, attributes, values } = landing(["fr-CH"]);
  assert.equal(document.documentElement.lang, "mul");
  assert.equal(heading.textContent, "Map Karte");
  assert.equal(attributes.get("aria-pressed"), "false");
  button.click();
  assert.equal(document.documentElement.lang, "de");
  assert.equal(heading.textContent, "Karte");
  assert.equal(attributes.get("aria-pressed"), "true");
  const config = JSON.parse(values.get("semio.os.config"));
  assert.equal(JSON.parse(config.preferences[preference]).events.at(-1).locale, "de");
});
