import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";

test("local Trinity config does not eagerly load generated inventory", () => {
  const source = readFileSync("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/JACK-PRODUCTION-READINESS-AND-PAGES-RELEASE/🗑️generated/jw/tree/✏️s/🧑‍💻dev/🎭️variants/🔱️trinity/🏗️builder/🌐️vite/🟦️.ts", "utf8");
  expect(source).not.toMatch(/import\s*\{[^}]*specificOsDevBuildInventoryV1[^}]*\}\s*from/u);
  expect(source).toMatch(/process\.env\.SEMIO_LOCAL_SITE === "1"[\s\S]*?\?[\s\S]*?PLAYGROUND_ASSET_PROVIDERS_V1[\s\S]*?: \(await import\(pathToFileURL/u);
  expect(source).toContain("catalogBuildInventoryV1(readRequiredCatalogProjectionV1(root))");
});
