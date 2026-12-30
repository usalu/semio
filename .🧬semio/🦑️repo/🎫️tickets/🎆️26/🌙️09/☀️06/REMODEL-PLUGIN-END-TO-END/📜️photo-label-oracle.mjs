import { readFile } from "node:fs/promises";
import { expect } from "@playwright/test";

const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗂️media/🧪️tests/🧫️fixtures/📇️photo-labels.json";
const fixture = JSON.parse(await readFile(path, "utf8"));
const labels = fixture.frames.map(id => fixture.priors.find(prior => prior.asset === id)?.name.trim() || id);
expect(labels).toEqual(fixture.labels);
console.log("Playwright neutral photo-label oracle passed");
