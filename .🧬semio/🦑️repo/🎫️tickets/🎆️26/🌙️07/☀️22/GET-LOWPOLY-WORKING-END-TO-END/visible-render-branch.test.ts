import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("Artifact metadata and rows use the full document", () => {
  const source = readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🕹️play-app/🦀️.rs", "utf8");
  expect(source.includes('let loaded_snapshot = if body_key == LOWPOLY_PLAY_BODY_ARTIFACT { doc.snapshot } else { projection };')).toBe(true);
  expect(source.includes('document_panel::render(LowpolyView { snapshot: doc.snapshot, config }, loaded, labels,')).toBe(true);
});
