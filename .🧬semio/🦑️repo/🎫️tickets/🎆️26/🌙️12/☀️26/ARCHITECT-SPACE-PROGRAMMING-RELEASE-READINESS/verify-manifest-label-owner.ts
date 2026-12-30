/** 🗺️ Checks that the shell rejects unresolved axes and renders only the requested manifest cell. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import { resolveManifestLabel } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🗺️manifest.ts";

const glossary = { native: { en: "Area", de: "Fläche" }, reuse: { en: "Space use", de: "Raumnutzung" } };
const axes = [["native", "en", "Area"], ["native", "de", "Fläche"], ["reuse", "en", "Space use"], ["reuse", "de", "Raumnutzung"]] as const;
const value = new Ajv().compile({ type: "string" });
for (const [terminology, locale, expected] of axes) {
  assert.ok(value(glossary[terminology][locale]));
  assert.equal(resolveManifestLabel(glossary, terminology, locale), expected);
}
for (const [terminology, locale] of [["invalid", "de"], ["native", "invalid"], ["reuse", "en-GB"]]) {
  assert.equal(resolveManifestLabel(glossary, terminology, locale), "");
  assert.equal(resolveManifestLabel("User-authored", terminology, locale), "User-authored");
}
for (const input of [null, {}, { native: glossary.native }, { ...glossary, reuse: { de: "Retained" } }, { ...glossary, reuse: { de: 21, en: "Other" } }]) {
  assert.equal(resolveManifestLabel(input, "reuse", "de"), "");
}
console.log("All exact manifest label cells and unresolved axes passed.");
