import assert from "node:assert/strict";
import { constants, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { applySiteFiles } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📤️publish/🔁️apply/🟦️.ts";
import { publishSite } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📤️publish/🟦️.ts";
import { SITE_FILE } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🔎️check/🟦️.ts";

const fixture = JSON.parse(readFileSync(resolve("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📤️publish/🔁️apply/🧪️tests/🔣️.json"), "utf8"));
const root = mkdtempSync(join(tmpdir(), "site-apply-")), target = join(root, "target"), staged = join(root, "staged");
const write = (base: string, files: Record<string, string>) => { for (const [path, value] of Object.entries(files)) { mkdirSync(dirname(join(base, path)), { recursive: true }); writeFileSync(join(base, path), value); } };
try {
  write(target, { ...fixture.before, ...fixture.foreign }); write(staged, fixture.after);
  const next = Object.keys(fixture.after), owned = new Set<string>(Object.keys(fixture.before)); let count = 0;
  assert.throws(() => applySiteFiles(staged, target, next, owned, (source, destination) => { copyFileSync(source, destination, constants.COPYFILE_EXCL); if (++count === 2) throw Error("injected failure"); }), /injected failure/);
  for (const [path, value] of Object.entries({ ...fixture.before, ...fixture.foreign })) assert.equal(readFileSync(join(target, path), "utf8"), value);
  assert.equal(existsSync(join(target, "assets/new.css")), false); assert.deepEqual(readdirSync(root).sort(), ["staged", "target"]);
  assert.deepEqual(applySiteFiles(staged, target, next, owned), { written: 2, removed: 2 });
  for (const [path, value] of Object.entries({ ...fixture.after, ...fixture.foreign })) assert.equal(readFileSync(join(target, path), "utf8"), value);
  assert.equal(existsSync(join(target, "assets/old.css")), false);
  const site = join(root, "site"), output = join(root, "nested", "output"), scratchRoot = join(root, "scratch"); mkdirSync(site); mkdirSync(scratchRoot); writeFileSync(join(site, "index.html"), "first"); writeFileSync(join(site, "CNAME"), "site.example\n"); writeFileSync(join(site, SITE_FILE), JSON.stringify({ files: [{ path: "index.html" }, { path: "CNAME" }] }));
  assert.deepEqual(publishSite(site, output, { scratchRoot }), { written: 3, removed: 0 }); assert.deepEqual(readdirSync(scratchRoot), []); mkdirSync(join(output, ".git")); writeFileSync(join(output, ".git/HEAD"), "ref"); writeFileSync(join(output, "README.md"), "notes");
  assert.throws(() => publishSite(site, output, { scratchRoot: output }), /inside source or target/); assert.equal(readFileSync(join(output, "index.html"), "utf8"), "first");
  assert.deepEqual(publishSite(site, output, { scratchRoot }), { written: 3, removed: 3 }); assert.deepEqual(readdirSync(scratchRoot), []); assert.equal(readFileSync(join(output, ".git/HEAD"), "utf8"), "ref"); assert.equal(readFileSync(join(output, "README.md"), "utf8"), "notes");
  assert.deepEqual(publishSite(site, output, { scratchRoot: root }), { written: 3, removed: 3 });
  const cnameTarget = join(root, "cname"); mkdirSync(cnameTarget); writeFileSync(join(cnameTarget, "CNAME"), "site.example\r\n"); assert.deepEqual(publishSite(site, cnameTarget), { written: 3, removed: 1 }); assert.equal(readFileSync(join(cnameTarget, "CNAME"), "utf8"), "site.example\n");
  const other = join(root, "other"); mkdirSync(other); writeFileSync(join(other, "CNAME"), "different.example\n"); assert.throws(() => publishSite(site, other), /CNAME/); assert.equal(readFileSync(join(other, "CNAME"), "utf8"), "different.example\n"); assert.equal(existsSync(join(other, "index.html")), false);
  const linked = join(root, "linked"); mkdirSync(linked); try { symlinkSync(join(site, "index.html"), join(linked, "index.html"), "file"); assert.throws(() => publishSite(site, linked), /non-regular/); assert.equal(readFileSync(join(site, "index.html"), "utf8"), "first"); } catch (error) { if (!["EPERM", "EACCES", "ENOTSUP"].includes((error as NodeJS.ErrnoException).code ?? "")) throw error; }
  console.log("rollback, recovery and repeat publish passed");
} finally { rmSync(root, { recursive: true, force: true }); }
