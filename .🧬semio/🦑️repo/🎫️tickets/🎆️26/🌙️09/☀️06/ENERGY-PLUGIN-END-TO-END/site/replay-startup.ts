/** 🔁️ Rebuilds the stable startup files against the unchanged, validated Pages payload. */
import {constants, cpSync, existsSync, readdirSync, readFileSync, writeFileSync} from "node:fs";
import {basename, join, relative, resolve, sep} from "node:path";
import {gzipSync} from "node:zlib";
import {staticSiteFindings, staticSiteIndex, staticSiteSelection, writeStaticSiteStorageWorker} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {LARGE, digest, kept, startup} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/release.mjs";
import patterns from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/startup.json";

const [origin, trial, previousBundle] = process.argv.slice(2);
if (!origin || !trial || !previousBundle) throw Error("Expected the published folder, a new candidate folder and its previously served shell tree");
const site = resolve(origin), candidate = resolve(trial);
if (existsSync(candidate)) throw Error(`${candidate} already exists`);
const release = JSON.parse(readFileSync(join(site, "release.json"), "utf8")) as {trees: string[]; large: Record<string, string>};
const page = readFileSync(join(site, "index.html"), "utf8");
const start = /<script type="module">(?:(?!<\/script>)[\s\S])*?\(\) => import\(("(?:[^"\\]|\\.)*")\)[\s\S]*?<\/script>/u.exec(page);
if (!start) throw Error("Missing the published startup script");
const previous = `/${previousBundle}/`;
if (!/^\/🧶️bundles\.[0-9a-f]{16}\/$/u.test(previous) || release.trees.includes(previous)) throw Error(`Invalid previous tree ${previous}`);
const findings = staticSiteFindings(site);
if (findings.length) throw Error(findings.join("\n"));

const keptTrees = new Set([...release.trees, previous].map(tree => tree.slice(1, -1)));
cpSync(site, candidate, {
  mode: constants.COPYFILE_FICLONE,
  recursive: true,
  filter(path) {
    const root = relative(site, path).split(sep)[0]!;
    return root !== ".git" && root !== ".DS_Store" && (!/\.[0-9a-f]{16}$/u.test(root) || keptTrees.has(root));
  },
});

const inventory = (tree: string): [string, Buffer][] => readdirSync(join(candidate, tree), {recursive: true, withFileTypes: true})
  .filter(entry => entry.isFile())
  .map(entry => {
    const path = join(entry.parentPath, entry.name);
    return [relative(candidate, path).split(sep).join("/"), readFileSync(path)];
  });
const assets = new Map(release.trees.flatMap(tree => inventory(tree.slice(1, -1))));
for (const pattern of patterns) if (!startup(assets.keys(), [pattern], () => ({})).length) throw Error(`No published file matches ${pattern}`);
const first = startup(assets.keys(), patterns, (path: string) => {
  const bytes = assets.get(path)!;
  return {size: bytes.length, wire: path.endsWith(".bin") ? bytes.length : gzipSync(bytes, {level: 6}).length};
});
const html = page.replace(start[0], () => `<script type="module" crossorigin src=${start[1]}></script>`);
const index = staticSiteIndex(html, staticSiteSelection("energy"), first, release.trees);
const retired = Object.fromEntries(inventory(previousBundle).filter(([, bytes]) => bytes.length >= LARGE).map(([name, bytes]) => [`/${name}`, digest(bytes)]));
await writeStaticSiteStorageWorker(candidate, kept(release, {trees: [previous], large: retired}), index);
for (const pageName of ["index.html", "404.html"]) writeFileSync(join(candidate, pageName), index);
const failures = staticSiteFindings(candidate);
if (failures.length) throw Error(failures.join("\n"));
console.log(`${basename(candidate)} keeps ${release.trees.length} active trees and one preceding shell, with ${first.length} startup files`);
