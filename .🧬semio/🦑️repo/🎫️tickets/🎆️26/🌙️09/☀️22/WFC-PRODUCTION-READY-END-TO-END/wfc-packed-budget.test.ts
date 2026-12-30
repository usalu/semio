import { expect, test } from "bun:test";
import { currentPublicationBytes } from "./wfc-packed-budget.ts";

test("only retained release assets are excluded from the site budget", () => {
  const files = [{ path: "index.html", bytes: 10 }, { path: "r/old/asset", bytes: 80 }, { path: "r/new/asset", bytes: 20 }];
  expect(currentPublicationBytes({ files })).toBe(110);
  expect(currentPublicationBytes({ assetReleases: ["old", "new"], files })).toBe(30);
  expect(currentPublicationBytes({ assetReleases: ["old"], files })).toBe(110);
});
