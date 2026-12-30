import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const scratch = process.argv[2];
assert.ok(scratch, "A ticket fixture directory is required.");
const workspace = resolve(import.meta.dir, "../../../../../../..");
const built = join(scratch, "d");
const packed = join(scratch, "p");
const target = join(scratch, "t");
const site = { ...sites.programming, documentStorage: "application" as const, requiredFiles: ["index.html", "assets/fixture.js", "en.xlsx", "de.xlsx"] };
const verify = async (directory: string) => {
  const script = join(import.meta.dir, "verify-pages.ts");
  const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "run", script, directory], {
    cwd: workspace, stdout: "inherit", stderr: "inherit",
  });
  assert.equal(await child.exited, 0, "The packed Pages fixture failed the Chromium gate.");
};
await mkdir(join(target, ".git"), { recursive: true });
const gitHead = "ref: refs/heads/main\n";
await writeFile(join(target, ".git", "HEAD"), gitHead);
await writeFile(join(target, "CNAME"), site.host + "\n");
await packStaticSite({ source: built, out: packed, versioned: site.versioned, documentStorage: site.documentStorage });
let previews = 0;
const receipt = await publishStaticSite({
  source: packed,
  target,
  site,
  image: await readFile(join(workspace, site.image)),
  verifyStaged: async ({ root, receipt }) => {
    assert.equal(existsSync(join(target, "index.html")), false, "The checkout was touched before verification.");
    assert.match(receipt.release ?? "", /^[a-f0-9]{12}$/);
    await verify(root);
    previews += 1;
  },
});
assert.equal(previews, 1);
assert.ok(receipt.release);
assert.equal(await readFile(join(target, ".git", "HEAD"), "utf8"), gitHead);
await verify(target);
console.log("Packed fixture passed Chromium before and after the Pages installation.");
