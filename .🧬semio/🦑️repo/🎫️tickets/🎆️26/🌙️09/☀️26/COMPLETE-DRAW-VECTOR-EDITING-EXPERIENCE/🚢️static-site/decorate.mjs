/** 🎀️ Finishes a draw distribution before the release stage digests it: drops what draw never loads, adds manifest, icons and social preview. */
import { copyFileSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [folder] = process.argv.slice(2);
if (!folder) throw Error("usage: decorate.mjs <distribution>");
const root = resolve(folder), assets = resolve(fileURLToPath(new URL(".", import.meta.url)), "assets"), origin = "https://draw.semio-tech.com/";
const description = "Vector drawing in the browser. / Vektorzeichnen im Browser.";
const drop = path => rmSync(join(root, path), { recursive: true, force: true });

for (const name of readdirSync(root)) if (name.endsWith(".html") && name !== "index.html" && name !== "404.html") drop(name);
drop("🖼️assets/🖼️images");
drop("🖼️assets/📦️packages");
drop("🖼️assets/🔍️resolver");
const sources = directory => readdirSync(directory, { withFileTypes: true }).forEach(entry => { const path = join(directory, entry.name); if (entry.isDirectory()) sources(path); else if (entry.name.endsWith(".3dm")) rmSync(path); });
sources(join(root, "🖼️assets"));
const development = directory => readdirSync(directory, { withFileTypes: true }).forEach(entry => { const path = join(directory, entry.name); if (entry.isDirectory()) development(path); else if (entry.name.endsWith(".d.ts") || entry.name === "🧾️sources.json" || entry.name === "🧾️transpile.json") rmSync(path); });
development(join(root, "🔌️plugin-modules"));
const metabolism = join(root, "🖼️assets/🌱️metabolism");
const prune = directory => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) prune(path);
    else if (!(entry.name === "📇️catalog.json" && directory.endsWith("🎨️representation"))) rmSync(path);
  }
  if (!readdirSync(directory).length) rmSync(directory, { recursive: true });
};
if (readdirSync(join(root, "🖼️assets")).includes("🌱️metabolism")) prune(metabolism);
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
for (const name of readdirSync(join(root, "🧶️bundles")).filter(name => name.endsWith(".wasm"))) {
  const path = join(root, "🧶️bundles", name), before = readFileSync(path), after = stripped(before);
  if (surface(before) !== surface(after)) throw Error(`${name} lost imports or exports`);
  writeFileSync(path, after);
}
/** 🔤️ The packed typst font set is shipped only when a bundle or a component core still names it. */
const named = directory => readdirSync(directory, { withFileTypes: true }).some(entry => { const path = join(directory, entry.name); if (entry.isDirectory()) return named(path); return /\.(?:m?js|wasm)$/.test(entry.name) && readFileSync(path).includes("guestslim-typst-fonts"); });
if (!named(root)) drop("🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin");
for (const name of ["social.png", "icon-192.png", "icon-512.png"]) copyFileSync(join(assets, name), join(root, name));
writeFileSync(join(root, "manifest.webmanifest"), `${JSON.stringify({ name: "semio · draw", short_name: "draw", description, start_url: "./", scope: "./", display: "standalone", background_color: "#001117", theme_color: "#001117", icons: [192, 512].map(size => ({ src: `icon-${size}.png`, sizes: `${size}x${size}`, type: "image/png" })) }, null, 2)}\n`);
const head = [
  `<link rel="manifest" href="/manifest.webmanifest" />`,
  `<meta name="theme-color" content="#001117" />`,
  `<link rel="canonical" href="${origin}" />`,
  `<meta property="og:type" content="website" />`,
  `<meta property="og:url" content="${origin}" />`,
  `<meta property="og:title" content="semio · draw" />`,
  `<meta property="og:description" content="${description}" />`,
  `<meta property="og:image" content="${origin}social.png" />`,
  `<meta property="og:image:width" content="1200" />`,
  `<meta property="og:image:height" content="630" />`,
  `<meta name="twitter:card" content="summary_large_image" />`,
].join("\n    ");
const withoutScript = `<noscript><style>html:not([data-semio-styled]) body{visibility:visible}</style><main style="font:1rem system-ui,sans-serif;padding:1rem"><p lang="en">This editor needs JavaScript. Allow it for this page and reload.</p><p lang="de">Dieser Editor braucht JavaScript. Bitte für diese Seite erlauben und neu laden.</p></main></noscript>`;
for (const name of ["index.html", "404.html"]) {
  const path = join(root, name), page = readFileSync(path, "utf8");
  if (page.includes("/@react-refresh")) throw Error(`${name} carries the development refresh preamble`);
  if (!page.includes("</head>")) throw Error(`${name} has no head`);
  if (!page.includes("<body>")) throw Error(`${name} has no body`);
  if (!page.includes(`rel="manifest"`)) writeFileSync(path, page.replace("</head>", `  ${head}\n  </head>`).replace("<body>", `<body>\n    ${withoutScript}`));
}
console.log("[decorate] done");
