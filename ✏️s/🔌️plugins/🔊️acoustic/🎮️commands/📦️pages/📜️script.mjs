import { mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";

const application = fileURLToPath(new URL("../../🎛️apps/acoustic/", import.meta.url));
const journalSchema = new URL("../../🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.schema.json", import.meta.url);
const requestedDestination = process.argv[2];
if (!requestedDestination || process.argv.length !== 3) {
  throw new Error("Provide exactly one static output directory.");
}
const destination = resolve(requestedDestination);
const source = resolve(application);
function contains(parent, child) {
  const path = relative(parent, child);
  return path !== ".." && !path.startsWith(".." + sep) && !isAbsolute(path);
}
if (contains(source, destination) || contains(destination, source)) {
  throw new Error("The static output directory must be outside the application source.");
}

const bundle = await Bun.build({
  entrypoints: [join(application, "app.mjs"), join(application, "analysis-export.worker.js"), join(application, "coverage.worker.js"), join(application, "specular.worker.js"), join(application, "spectrum.worker.js")],
  target: "browser",
  naming: "[name].[ext]",
  minify: true,
  throw: false,
});
if (!bundle.success) throw new Error(bundle.logs.join("\n") || "Unable to bundle the browser application.");
const entries = new Map(bundle.outputs.map((entry) => [basename(entry.path), entry]));
const assetNames = ["app.js", "analysis-export.worker.js", "coverage.worker.js", "specular.worker.js", "spectrum.worker.js"];
if (entries.size !== assetNames.length || assetNames.some((name) => !entries.has(name))) {
  throw new Error("The browser app or worker bundle is missing.");
}
const javascript = await Promise.all(assetNames.map(async (name) => [name, new Uint8Array(await entries.get(name).arrayBuffer())]));

const html = await readFile(join(application, "index.html"), "utf8");
if (!html.includes("./app.mjs")) throw new Error("The application entry point is missing.");
const files = [
  ...javascript,
  ["styles.css", await readFile(join(application, "styles.css"))],
  ["scene.schema.json", await readFile(join(application, "scene.schema.json"))],
  ["project.schema.json", await readFile(join(application, "project.schema.json"))],
  ["simulation.schema.json", await readFile(join(application, "simulation.schema.json"))],
  ["coverage.schema.json", await readFile(join(application, "coverage.schema.json"))],
  ["specular.schema.json", await readFile(join(application, "specular.schema.json"))],
  ["modes.schema.json", await readFile(join(application, "modes.schema.json"))],
  ["modes-request.schema.json", await readFile(join(application, "modes-request.schema.json"))],
  ["mode-pressure.schema.json", await readFile(join(application, "mode-pressure.schema.json"))],
  ["frequency-response.schema.json", await readFile(join(application, "frequency-response.schema.json"))],
  ["binaural-correlation.schema.json", await readFile(join(application, "binaural-correlation.schema.json"))],
  ["journal.schema.json", await readFile(journalSchema)],
  [".nojekyll", ""],
  ["offline.js", await readFile(join(application, "offline.js"))],
  ["index.html", html.replace("./app.mjs", "./app.js").replace("</body>", '<script defer src="./offline.js"></script>\n  </body>')],
];

const worker = await readFile(join(application, "offline.worker.js"), "utf8");
const assets = files.filter(([name]) => !name.startsWith(".")).map(([name, content]) => ({
  path: "./" + name,
  integrity: "sha256-" + createHash("sha256").update(content).digest("base64"),
}));
const version = createHash("sha256").update(worker).update(JSON.stringify(assets)).digest("hex");
files.push(["acoustic-sw.js", "const release = " + JSON.stringify({ version, assets }) + ";\n" + worker]);

await mkdir(destination, { recursive: true });
for (const [name, content] of files) {
  const output = join(destination, name);
  const temporary = output + ".incoming-" + process.pid;
  try {
    await writeFile(temporary, content, { flag: "wx" });
    await rename(temporary, output);
  } finally {
    await rm(temporary, { force: true });
  }
}
console.log("Acoustic Pages build: " + destination + " (" + javascript.reduce((sum, [, contents]) => sum + contents.length, 0) + " bytes of bundled JavaScript)");
