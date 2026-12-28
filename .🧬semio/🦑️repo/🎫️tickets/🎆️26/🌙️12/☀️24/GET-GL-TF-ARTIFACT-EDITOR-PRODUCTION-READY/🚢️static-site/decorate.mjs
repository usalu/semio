/** 🎀️ Finishes a glTF editor distribution before the release stage digests it: drops development files and names, adds manifest, icons and social preview. */
import { copyFileSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🪪️site/🔣️.json" with { type: "json" };

const [folder] = process.argv.slice(2);
if (!folder) throw Error("usage: decorate.mjs <distribution>");
const root = resolve(folder), assets = resolve(fileURLToPath(new URL(".", import.meta.url)), "assets"), site = sites["stdio-gltf"];
const description = Object.values(site.text).map(text => text.summary).join(" / ");

for (const name of readdirSync(root)) if (name.endsWith(".html") && name !== "index.html" && name !== "404.html") rmSync(join(root, name));
const clean = directory => readdirSync(directory, { withFileTypes: true }).forEach(entry => {
  const path = join(directory, entry.name);
  if (entry.isDirectory()) clean(path);
  else if (/\.(?:3dm|map|d\.ts)$/.test(entry.name) || entry.name === "🧾️sources.json" || entry.name === "🧾️transpile.json") rmSync(path);
});
clean(root);
/** ✂️ Removes debug names and producer notes of engine modules: standard custom sections that no program reads. */
const stripped = bytes => {
  const kept = [bytes.subarray(0, 8)];
  const number = from => { let value = 0, shift = 0, at = from, byte; do { byte = bytes[at++]; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128); return [value, at]; };
  for (let at = 8; at < bytes.length;) {
    const [size, body] = number(at + 1), end = body + size;
    let name = "";
    if (bytes[at] === 0) { const [length, text] = number(body); name = bytes.subarray(text, text + length).toString(); }
    if (!(name === "name" || name === "producers" || name.startsWith(".debug"))) kept.push(bytes.subarray(at, end));
    at = end;
  }
  return Buffer.concat(kept);
};
const surface = bytes => { const module = new WebAssembly.Module(bytes); return JSON.stringify([WebAssembly.Module.imports(module), WebAssembly.Module.exports(module)]); };
const bundles = join(root, "🧶️bundles");
for (const name of readdirSync(root).includes("🧶️bundles") ? readdirSync(bundles).filter(name => name.endsWith(".wasm")) : []) {
  const before = readFileSync(join(bundles, name)), after = stripped(before);
  if (surface(before) !== surface(after)) throw Error(`${name} lost imports or exports`);
  writeFileSync(join(bundles, name), after);
}
/** 🔤️ The packed typst font set is shipped only when a bundle or a component core still names it. */
const named = directory => readdirSync(directory, { withFileTypes: true }).some(entry => { const path = join(directory, entry.name); if (entry.isDirectory()) return named(path); return /\.(?:m?js|wasm)$/.test(entry.name) && readFileSync(path).includes("guestslim-typst-fonts"); });
if (!named(root)) rmSync(join(root, "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin"), { force: true });
const icons = [32, 192, 512];
for (const name of ["social.png", ...icons.map(size => `icon-${size}.png`)]) copyFileSync(join(assets, name), join(root, name));
writeFileSync(join(root, "manifest.webmanifest"), `${JSON.stringify({ name: site.name, short_name: "glTF", description, start_url: "./", scope: "./", display: "standalone", background_color: "#001117", theme_color: "#001117", icons: [192, 512].map(size => ({ src: `icon-${size}.png`, sizes: `${size}x${size}`, type: "image/png" })) }, null, 2)}\n`);
const head = [
  `<link rel="icon" type="image/png" href="/icon-32.png" />`,
  `<link rel="manifest" href="/manifest.webmanifest" />`,
  `<meta name="theme-color" content="#001117" />`,
].join("\n    ");
const withoutScript = `<noscript><style>html:not([data-semio-styled]) body{visibility:visible}</style><main style="font:1rem system-ui,sans-serif;padding:1rem"><p lang="en">This editor needs JavaScript. Allow it for this page and reload.</p><p lang="de">Dieser Editor braucht JavaScript. Bitte für diese Seite erlauben und neu laden.</p></main></noscript>`;
const path = join(root, "index.html");
let page = readFileSync(path, "utf8");
if (page.includes("/@react-refresh")) throw Error("index.html carries the development refresh preamble");
if (!page.includes("</head>") || !page.includes("<body>")) throw Error("index.html has no head or body");
if (!page.includes(`rel="manifest"`)) writeFileSync(path, page.replace(/\s*<link\b[^>]*\brel="(?:shortcut )?icon"[^>]*>/gu, "").replace("</head>", `  ${head}\n  </head>`).replace("<body>", `<body>\n    ${withoutScript}`));
console.log("[decorate] done");
