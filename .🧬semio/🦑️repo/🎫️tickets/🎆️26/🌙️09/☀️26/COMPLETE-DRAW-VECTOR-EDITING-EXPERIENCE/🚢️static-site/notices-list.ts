/** 📚️ The notices of what is in a built site: the modules the bundler emitted, the crates the cut's lock links into the shipped components, the fonts in the folder and the code copied into our tree. Usage: bun notices-list.ts <tools-tree> <site> <modules.txt> <snapshot> <cut> <output-folder> */
import { existsSync, readFileSync, readdirSync, realpathSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [tools, site, modules, snapshot, cut, output] = process.argv.slice(2).map(one => resolve(one));
const d = `${tools}/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev`;
const { rustCratesV1, packageNoticeV1, fontNoticeV1 } = await import(`${d}/🚚️distribution/📜️notices/🟦️.ts`);
const { preflightClosureV1 } = await import(`${tools}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/🟦️.ts`);
const { preparedRendererRowsV1 } = await import(`${d}/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts`);
const manifest = (directory: string) => JSON.parse(readFileSync(join(directory, "package.json"), "utf8"));
const rows: { kind: string; name: string; version: string; licence: string; text: string }[] = [], missing: string[] = [], composed: string[] = [];
const files = (folder: string): string[] => (readdirSync(folder, { recursive: true }) as string[]).map(name => join(folder, name));

async function add(kind: string, directory: string, name: string, version: string, expression: string, authors: string, licenceFile?: string) {
  const notice = await packageNoticeV1({ name, version, expression, directory, authors, licenceFile }, apache);
  if (notice.problem || !notice.text) return void missing.push(`${kind} ${notice.problem ?? `${name} ${version}: no text`}`);
  if (!notice.text.includes("\n---- ")) composed.push(`${kind} ${name} ${version} (${expression}): ships no licence file, standard text used`);
  const extra = readdirSync(directory).filter(one => /^notice/iu.test(one) && !notice.text!.includes(`---- ${one} ----`)).map(one => `---- ${one} ----\n${readFileSync(join(directory, one), "utf8")}`);
  rows.push({ kind, name, version, licence: expression || "see the text", text: [notice.text, ...extra].join("\n") });
}

const sources = new Map<string, string>(), registry = `${process.env.CARGO_HOME}/registry/src`;
for (const index of readdirSync(registry)) for (const crate of readdirSync(join(registry, index))) if (!sources.has(crate)) sources.set(crate, join(registry, index, crate));
const apache = [...sources.values()].map(one => join(one, "LICENSE-APACHE")).filter(existsSync).map(one => readFileSync(one, "utf8"))[0];
const siteConfiguration = await Bun.file(`${d}/🚚️distribution/🪪️site/🔣️.json`).json();
const declared: string[] = JSON.stringify(siteConfiguration).match(/"components":\[[^\]]*\]/g)!.flatMap(one => JSON.parse(`{${one}}`).components);
const components = [...declared.filter(one => /draw/i.test(one)), ...preparedRendererRowsV1("draw").map((row: any) => row.manifest)];
const crates = await rustCratesV1(cut, components, preflightClosureV1, sources);
missing.push(...crates.problems);
for (const { name, version } of crates.crates) {
  const directory = sources.get(`${name}-${version}`);
  if (!directory) { missing.push(`crate ${name} ${version}: source not on this machine`); continue; }
  const one = (Bun.TOML.parse(readFileSync(join(directory, "Cargo.toml"), "utf8")) as any).package;
  await add("crate", directory, name, version, one.license ?? "", (one.authors ?? []).join(", "), one["license-file"]);
}

const packages = new Map<string, string>();
for (const line of readFileSync(modules, "utf8").split("\n")) {
  const at = line.indexOf("node_modules/");
  if (at < 0) continue;
  const found = /^((?:@[^/]+\/)?[^/]+)\//u.exec(line.slice(line.lastIndexOf("node_modules/") + 13))?.[1];
  const direct = resolve(snapshot, line);
  let directory = existsSync(direct) ? dirname(realpathSync(direct)) : join(snapshot, "node_modules", found ?? "");
  while (directory !== "/" && !(existsSync(join(directory, "package.json")) && manifest(directory).name && manifest(directory).version)) directory = dirname(directory);
  if (directory === "/") missing.push(`npm module without a package: ${line}`);
  else packages.set(`${manifest(directory).name} ${manifest(directory).version}`, directory);
}
for (const name of ["@bytecodealliance/preview2-shim", "@bytecodealliance/jco-transpile", "vite"]) {
  const directory = [join(snapshot, "node_modules", name), join(tools, "node_modules", name)].find(one => existsSync(join(one, "package.json")));
  if (directory) packages.set(`${name} ${manifest(directory).version}`, realpathSync(directory)); else missing.push(`npm ${name}: not installed here`);
}
for (const directory of packages.values()) {
  const one = manifest(directory);
  if (String(one.name).startsWith("@semio-tech/")) continue;
  await add("npm", directory, one.name, one.version, one.name === "webgl-constants" ? "MIT" : typeof one.license === "string" ? one.license : one.license?.type ?? "", typeof one.author === "string" ? one.author : one.author?.name ?? "");
}

const rust = `${process.env.HOME}/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/share/doc/rust`;
const standard = ["licenses/MIT.txt", "licenses/Apache-2.0.txt", "licenses/LLVM-exception.txt", "COPYRIGHT-library.html"].filter(name => existsSync(join(rust, name)));
const plain = (text: string) => text.replace(/<style[\s\S]*?<\/style>/gu, "").replace(/<[^>]+>/gu, "").replace(/&lt;/gu, "<").replace(/&gt;/gu, ">").replace(/&quot;/gu, '"').replace(/&#39;/gu, "'").replace(/&amp;/gu, "&").replace(/\n\s*\n+/gu, "\n\n");
if (standard.length === 4) rows.push({ kind: "runtime", name: "Rust standard library (std, alloc, core and what is inside them)", version: "nightly-2026-07-20", licence: "MIT OR Apache-2.0", text: standard.map(name => `---- ${name} ----\n${name.endsWith(".html") ? plain(readFileSync(join(rust, name), "utf8")) : readFileSync(join(rust, name), "utf8")}`).join("\n") });
else missing.push("runtime Rust standard library: no licence text");

const fonts = new Map<string, Set<string>>(), unnamed: string[] = [];
for (const path of files(site).filter(one => /\.(ttf|otf)$/iu.test(one) && !/KaTeX_/u.test(one))) {
  const notice = fontNoticeV1(new Uint8Array(readFileSync(path)));
  const family = /Libertinus/u.test(path) ? "Libertinus" : /NotoColorEmoji/u.test(path) ? "Noto Color Emoji" : /noto-emoji|emoji-fallback/u.test(path) ? "Noto Emoji" : /MapLabelSans/u.test(path) ? "MapLabelSans" : /share-tech-mono/u.test(path) ? "Share Tech Mono" : /kelly-slab/u.test(path) ? "Kelly Slab" : /anta/u.test(path) ? "Anta" : path.slice(site.length + 1);
  if (!notice.copyright) unnamed.push(path.slice(site.length + 1));
  fonts.set(family, (fonts.get(family) ?? new Set()).add(`${notice.copyright}${notice.licence ? `\n${notice.licence}` : ""}`.trim()));
}
const ofl = readFileSync(join(snapshot, "node_modules/pdfjs-dist/standard_fonts/LICENSE_LIBERATION"), "utf8"), body = ofl.slice(Math.max(0, ofl.indexOf("SIL OPEN FONT LICENSE Version 1.1")));
for (const [family, holders] of [...fonts].sort()) {
  const named = [...holders].filter(Boolean).join("\n");
  if (!named) { missing.push(`font ${family}: no copyright or licence in the file`); continue; }
  rows.push({ kind: "font", name: `Font ${family}`, version: "", licence: /Open Font|OFL|openfontlicense|scripts\.sil/iu.test(named) || family !== "MapLabelSans" ? "OFL-1.1" : "see the text", text: `${named}\n\n${body}` });
}

const lucide = readFileSync(join(dirname(process.argv[1]!), "lucide-licence.txt"), "utf8");
rows.push({ kind: "copied", name: "Lucide (the icons were derived from it)", version: "", licence: "ISC and MIT", text: `https://github.com/lucide-icons/lucide\n\n${lucide}` });
rows.push({ kind: "copied", name: "gemoji (the emoji shortcode table)", version: "", licence: "MIT", text: `https://github.com/github/gemoji\n\n${readFileSync(join(dirname(process.argv[1]!), "gemoji-licence.txt"), "utf8")}` });
const typst = [...sources].find(([key]) => /^typst-assets-\d/u.test(key));
if (typst && crates.crates.some((one: any) => one.name === "typst-assets")) rows.push({ kind: "copied", name: "Typst assets (fonts)", version: "", licence: "see the text", text: readFileSync(join(typst[1], "NOTICE"), "utf8") });
for (const [title, file] of [["pdf.js standard fonts: Foxit", "LICENSE_FOXIT"], ["pdf.js standard fonts: Liberation", "LICENSE_LIBERATION"]]) rows.push({ kind: "copied", name: title!, version: "", licence: "see the text", text: readFileSync(join(snapshot, "node_modules/pdfjs-dist/standard_fonts", file!), "utf8") });

const title = (row: (typeof rows)[number]) => `${row.name} ${row.version}`.trim();
const order = (a: (typeof rows)[number], b: (typeof rows)[number]) => a.kind.localeCompare(b.kind) || title(a).localeCompare(title(b));
const semio = [["semio", join(tools, "LICENSE.md")], ["semio assets", join(tools, "🧰️framework/🔨️modules/🖼️assets/LICENSE.md")]].map(([name, file]) => `==== ${name} ====\n\n${readFileSync(file!, "utf8")}`);
mkdirSync(output, { recursive: true });
writeFileSync(join(output, "LICENSES.txt"), [...semio, ...rows.sort(order).map(row => `==== ${title(row)} ====\n\n${row.text}`)].join("\n\n"));
writeFileSync(join(output, "packages.json"), JSON.stringify(rows.map(row => ({ kind: row.kind, title: title(row), licence: row.licence })), null, 1));
writeFileSync(join(output, "report.json"), JSON.stringify({ counts: rows.reduce((all: any, row) => ({ ...all, [row.kind]: (all[row.kind] ?? 0) + 1 }), {}), missing, composed, unnamedFonts: unnamed, moreThanNotice: rows.filter(row => /GPL|MPL|EPL|CDDL|CC-BY|SSPL/u.test(row.licence)).map(row => `${title(row)}: ${row.licence}`), licences: rows.reduce((all: any, row) => ({ ...all, [row.licence]: (all[row.licence] ?? 0) + 1 }), {}) }, null, 1));
