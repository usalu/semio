/** 🔎️ Judges a built folder against the GitHub Pages limits and for leaks; prints file, kind and count only, never a matched text. */
import { lstatSync, readdirSync, readFileSync, statSync } from "node:fs";
import { hostname, userInfo } from "node:os";
import { join, relative, resolve } from "node:path";
import { gunzipSync } from "node:zlib";
import { GUEST_RUNTIME_ASSET_FILES, RUNTIME_ASSET_CHANNELS } from "../../../../../../../../🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🟦️.ts";

const folder = process.argv[2];
if (!folder) throw Error("usage: scan.mjs <folder>");
const root = resolve(folder), failures = [], warnings = [];
const fail = (file, kind, count = 1) => failures.push({ file, kind, count }), warn = (file, kind, count = 1) => warnings.push({ file, kind, count });
const fileLimit = 100 * 1024 * 1024, totalLimit = 1_000_000_000;
const escaped = text => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const identity = [userInfo().username, hostname().split(".")[0], ...(process.env.SCAN_PRIVATE_WORDS ?? "").split(",")].filter(word => word && word.length > 3);
const leaks = [
  ["local-path", /\/Users\/[^/\s"'`]+\/|\/home\/[^/\s"'`]+\/|\/private\/(?:var|tmp)\/|\/var\/folders\/|\/Volumes\/[^/\s"'`]+\/|[A-Z]:\\{1,2}Users\\/g],
  ["email", /[A-Za-z0-9._%+-]{2,}@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.(?:com|org|net|de|ch|at|io|edu|eu|tech|dev)\b/g],
  ["token", /\b(?:ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,}|sk-[A-Za-z0-9_-]{32,}|AKIA[0-9A-Z]{16}|AIza[0-9A-Za-z_-]{35}|xox[baprs]-[A-Za-z0-9-]{10,}|eyJ[A-Za-z0-9_-]{10,}\.eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,})|-----BEGIN [A-Z ]*PRIVATE KEY-----[\r\n]/g],
  ["localhost", /\b(?:localhost:\d+|127\.0\.0\.1|0\.0\.0\.0:\d+)\b|(?:https?|wss?):\/\/(?:localhost|\[::1\])/g],
  ...identity.map(word => ["private-name", new RegExp(`(?<![A-Za-z])${escaped(word)}(?![A-Za-z])`, "gi")]),
];
let total = 0, files = 0;
const walk = directory => {
  const names = readdirSync(directory), folded = new Set();
  for (const name of names) {
    if (directory === root && name === ".git") continue;
    const path = join(directory, name), file = relative(root, path), stat = lstatSync(path), key = name.normalize("NFC").toLowerCase();
    if (folded.has(key)) fail(file, "letter-case-collision");
    folded.add(key);
    if (name !== name.normalize("NFC")) fail(file, "file-name-not-nfc");
    if (file.length > 256) fail(file, "path-longer-than-256");
    if (stat.isSymbolicLink()) { fail(file, "symlink"); continue; }
    if (stat.isDirectory()) { walk(path); continue; }
    files++;
    total += stat.size;
    if (stat.size > fileLimit) fail(file, `file-over-100-MiB (${(stat.size / 1048576).toFixed(0)} MiB)`);
    if (name.endsWith(".map")) fail(file, "source-map");
    if (name.endsWith(".d.ts") || name === "🧾️sources.json") fail(file, "development-metadata");
    const stored = readFileSync(path), text = (name.endsWith(".gz.bin") ? gunzipSync(stored) : stored).toString("latin1");
    if (/\.(?:m?js|css)$/.test(name) && /\/[/*][#@] sourceMappingURL=/.test(text)) fail(file, "source-map-reference");
    const licence = /licen[cs]e|notice|ofl|copying/i.test(name);
    if (/\.(?:m?js|wasm|gz\.bin)$/.test(name) && (name.endsWith(".gz.bin") ? gunzipSync(stored) : stored).includes("guestslim-typst-fonts") && !statSync(join(root, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin"), { throwIfNoEntry: false })) fail(file, "runtime-asset-missing (typst fonts)");
    const plain = (name.endsWith(".gz.bin") ? gunzipSync(stored) : stored).toString("latin1");
    const switches = plain.match(/VITE_S_OPENING_[A-Z_]*["'`]?\s*:\s*["'`][^"'`]+["'`]/g)?.length;
    if (switches) fail(file, "test-switch-set (VITE_S_OPENING_*)", switches);
    const diagnostics = plain.match(/VITE_[A-Z_]*DIAGNOSTICS["'`]?\s*:\s*["'`](?!0["'`]|false["'`])[^"'`]+["'`]/g)?.length;
    if (diagnostics) fail(file, "diagnostic-switch-set", diagnostics);
    const hooks = plain.match(/semio-test:/g)?.length;
    if (hooks) fail(file, "test-hook (semio-test: keys)", hooks);
    const tickets = (name.endsWith(".gz.bin") ? gunzipSync(stored) : stored).toString("utf8").split("🎫️tickets/").length - 1;
    if (tickets) fail(file, "ticket-path", tickets);
    for (const [kind, pattern] of leaks) {
      const count = text.match(pattern)?.length;
      if (count) (kind === "email" && licence ? warn : fail)(file, kind, count);
    }
    if (/\.m?js$/.test(name)) {
      const count = text.match(/SharedArrayBuffer|crossOriginIsolated/g)?.length;
      if (count) warn(file, "needs-review-cross-origin-isolation", count);
    }
  }
};
walk(root);
for (const name of ["index.html", "404.html", ".nojekyll", "CNAME", "README.md"]) if (!readdirSync(root).includes(name)) fail(name, "missing");
for (const { id, route, directory, files: names } of RUNTIME_ASSET_CHANNELS) for (const name of names) {
  const expected = [`${route.slice(1)}/${name}`, ...GUEST_RUNTIME_ASSET_FILES.some(one => one.channel === id && one.file === name) ? [`renderer-modules/package-assets/${directory}/${name}`] : []];
  for (const file of expected) if (!statSync(join(root, file), { throwIfNoEntry: false })?.isFile()) fail(file, "runtime-asset-missing");
}
if (readdirSync(root).includes("CNAME") && readFileSync(join(root, "CNAME"), "utf8").trim() !== "draw.semio-tech.com") fail("CNAME", "wrong-host");
if (total > totalLimit) fail(".", `total-over-1-GB (${(total / 1e6).toFixed(0)} MB)`);
for (const { file, kind, count } of warnings) console.log(`[scan] warn ${kind} ×${count} ${file}`);
for (const { file, kind, count } of failures) console.log(`[scan] FAIL ${kind} ×${count} ${file}`);
console.log(`[scan] ${files} files, ${(total / 1e6).toFixed(1)} MB, ${failures.length} failures, ${warnings.length} warnings`);
process.exitCode = failures.length ? 1 : 0;
