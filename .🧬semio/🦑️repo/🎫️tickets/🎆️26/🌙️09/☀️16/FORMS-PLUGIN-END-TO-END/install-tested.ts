/** 📤️ Installs the packed bytes a preview served, and the journeys accepted, into the Pages checkout and compares every file: `install-tested.ts <preview work folder> <journey report> [--dry-run]`. */
import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { publishStaticSite, type StaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const [work, report, flag] = process.argv.slice(2), root = resolve(import.meta.dir, "../../../../../../.."), site: StaticSite = sites.forms;
if (!work || !report || (flag !== undefined && flag !== "--dry-run")) throw Error("usage: install-tested.ts <preview work folder> <journey report> [--dry-run]");
const { stats } = JSON.parse(await readFile(report, "utf8")) as { stats: { expected: number; unexpected: number; flaky: number; skipped: number } };
if (stats.expected === 0 || stats.unexpected || stats.flaky || stats.skipped) throw Error(`The journeys did not all pass: ${JSON.stringify(stats)}`);
const target = join(dirname(root), "forms.semio-tech.com"), tested = join(work, "v");
const files = async (folder: string): Promise<Map<string, string>> => {
  const rows = (await readdir(folder, { recursive: true, withFileTypes: true })).filter((entry) => entry.isFile()).map((entry) => join(entry.parentPath, entry.name)).filter((path) => !relative(folder, path).startsWith(".git/"));
  return new Map(await Promise.all(rows.map(async (path) => [relative(folder, path), createHash("sha256").update(await readFile(path)).digest("hex")] as const)));
};
const dryRun = flag === "--dry-run";
const receipt = await publishStaticSite({ source: join(work, "b"), target, site, image: await readFile(join(root, site.image)), forbiddenWords: [userInfo().username], dryRun });
console.log(`${dryRun ? "Would install" : "Installed"} release ${receipt.release}: ${receipt.files.length} files, ${stats.expected} journeys passed on these bytes`);
if (!dryRun) {
  const [want, have] = await Promise.all([files(tested), files(target)]);
  const host = async (folder: string) => (await readFile(join(folder, "CNAME"), "utf8")).trim(), sameHost = (await host(tested)) === (await host(target));
  const wrong = [...want].filter(([path, hash]) => have.get(path) !== hash && !(path === "CNAME" && sameHost)).map(([path]) => path), extra = [...have.keys()].filter((path) => !want.has(path));
  if (wrong.length) throw Error(`Differs from the tested copy: ${wrong.slice(0, 5).join(", ")}`);
  console.log(`Compared ${want.size} files: identical to the tested copy; kept in the checkout: ${extra.join(", ") || "nothing else"}`);
}
