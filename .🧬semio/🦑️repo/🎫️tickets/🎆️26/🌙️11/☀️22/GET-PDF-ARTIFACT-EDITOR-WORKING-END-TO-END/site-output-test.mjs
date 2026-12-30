import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, symlinkSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { siteOutput, markSiteOutput } from "./site-output.mjs";
const root = mkdtempSync(join(import.meta.dirname, "🗑️generated/site-output-test-"));
try {
  for (const name of ["../escape", "/tmp/escape", ".", "a/b", "a\\b", ""]) assert.throws(() => siteOutput(root, name, true));
  const site = siteOutput(root, "valid-site", true);
  mkdirSync(site);
  assert.throws(() => siteOutput(root, "valid-site", true));
  markSiteOutput(site);
  assert.equal(siteOutput(root, "valid-site", true), site);
  symlinkSync(site, join(root, "link"), "dir");
  assert.throws(() => siteOutput(root, "link", true));
  mkdirSync(join(root, "other"));
  writeFileSync(join(root, "other", ".semio-pdf-site"), "other");
  assert.throws(() => siteOutput(root, "other", true));
  console.log("site output confinement: passed");
} finally { rmSync(root, {recursive:true, force:true}); }
