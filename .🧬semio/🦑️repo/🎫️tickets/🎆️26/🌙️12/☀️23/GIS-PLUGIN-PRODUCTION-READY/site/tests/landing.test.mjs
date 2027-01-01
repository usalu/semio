/** 🧪 Verifies the landing page language selection and localized link text. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { JSDOM } from "jsdom";

const html = readFileSync(new URL("../start/index.html", import.meta.url), "utf8");
const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
const preference = "os.config.ui-preferences";

function landing(languages, stored, language) {
  const values = new Map([["semio.os.config", JSON.stringify({
    version: 1,
    preferences: { [preference]: JSON.stringify({ version: 1, events: [{ mutation: "setLocale", locale: stored }] }) },
  })]]);
  const attributes = new Map([["aria-pressed", html.match(/data-language="de"[^>]+aria-pressed="([^"]+)"/)[1]]]);
  const controls = { hidden: /<fieldset[^>]*\bhidden\b/u.test(html) };
  const heading = { dataset: { en: "Map", de: "Karte" }, textContent: "Map Karte" };
  const previews = [...html.matchAll(/<img [^>]+data-alt-en="([^"]*)" data-alt-de="([^"]*)" alt="([^"]*)"[^>]*>/gu)].map(([, en, de, alt]) => ({
    alt, en, de,
    getAttribute: (name) => name === "data-alt-en" ? en : de,
  }));
  const button = {
    dataset: { language: "de" },
    setAttribute: (key, value) => attributes.set(key, value),
    addEventListener: (_name, callback) => {
      button.hiddenDuringBinding = controls.hidden;
      button.click = callback;
    },
  };
  const document = {
    getElementById: (id) => id === "landing-language" ? controls : null,
    documentElement: { lang: html.match(/<html lang="([^"]*)">/)[1] },
    querySelectorAll: (selector) => ({
      "[data-en]": [heading],
      "[data-alt-en]": previews,
      "[data-language]": [button],
    })[selector],
  };
  runInNewContext(script, {
    document,
    navigator: { languages, language },
    localStorage: { getItem: (key) => values.get(key), setItem: (key, value) => values.set(key, value) },
  });
  return { document, attributes, heading, button, controls, previews, values };
}

test("links have bilingual names before scripts run", () => {
  assert.match(html, /href="\/map\/"[\s\S]*<span lang="en">Map<\/span>[\s\S]*<span lang="de">Karte<\/span>/);
  assert.match(html, /href="\/terrain\/"[\s\S]*<span lang="en">Terrain<\/span>[\s\S]*<span lang="de">Gelände<\/span>/);
});

test("exposes language controls only after their actions are available", () => {
  assert.match(html, /<fieldset id="landing-language" hidden /u);
  const { button, controls } = landing(["fr"]);
  assert.equal(button.hiddenDuringBinding, true);
  assert.equal(controls.hidden, false);
  assert.equal(typeof button.click, "function");
});

test("the script-disabled page exposes the map and terrain previews without inactive controls", () => {
  const url = "https://gis.example/";
  const staticPage = new JSDOM(html, { url });
  const interactivePage = new JSDOM(html, { url, runScripts: "dangerously" });
  try {
    const { document, getComputedStyle } = staticPage.window;
    const controls = document.getElementById("landing-language");
    assert.equal(getComputedStyle(controls).display, "none");
    const editors = [...document.querySelectorAll("main a.app")];
    assert.deepEqual(editors.map((editor) => editor.pathname), ["/map/", "/terrain/"]);
    assert.deepEqual(editors.map((editor) => [...document.getElementById(editor.getAttribute("aria-labelledby")).children].map((caption) => caption.lang)), [["en", "de"], ["en", "de"]]);
    const live = interactivePage.window.document;
    assert.equal(interactivePage.window.getComputedStyle(live.getElementById("landing-language")).display, "flex");
    live.querySelector('[data-language="de"]').click();
    assert.equal(live.getElementById("map-title").textContent, "Karte");
    assert.equal(live.getElementById("terrain-title").textContent, "Gelände");
  } finally {
    staticPage.window.close();
    interactivePage.window.close();
  }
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

test("real previews keep descriptions when no language can be selected", () => {
  const { previews } = landing(["fr-CH"], "fr");
  assert.equal(previews.length, 2);
  for (const { en, de, alt } of previews) {
    assert.ok(alt.includes(en));
    assert.ok(alt.includes(de));
  }
});

test("uses the browser language when the preferred language list is empty", () => {
  const { document, heading, previews } = landing([], "fr", "de-CH");
  assert.equal(document.documentElement.lang, "de");
  assert.equal(heading.textContent, "Karte");
  assert.equal(previews.length, 2);
  for (const { de, alt } of previews) assert.equal(alt, de);
});
