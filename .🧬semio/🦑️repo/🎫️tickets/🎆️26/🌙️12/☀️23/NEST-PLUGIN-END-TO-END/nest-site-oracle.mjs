import { readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import Ajv from "ajv";

const [contributionFile, schemaFile, packedSchemaFile, packedManifestFile] = process.argv.slice(2);
const read = path => JSON.parse(readFileSync(path, "utf8"));
const { site: siteFile } = read(contributionFile);
const site = read(siteFile);
const ajv = new Ajv({ strict: false });
const check = ajv.compile(read(schemaFile));
if (!check(site)) throw Error(JSON.stringify(check.errors));
const variants = site.editors.map(({ variant }) => variant).sort();
if (variants.join(",") !== "nest2d,nest3d" || site.staticLocalStorage !== true) {
  throw Error("Both isolated Nest Pages routes are required");
}
if (site.engines.join(",") !== "editor,graph,surface") throw Error("Unexpected Nest renderer engine roster");
for (const image of [site.icon, ...site.editors.map(({ picture }) => picture)]) {
  const file = join(dirname(siteFile), image);
  if (!statSync(file).isFile() || !readFileSync(file, "utf8").startsWith("<svg ")) throw Error(image);
}
console.log("Ajv validated both Nest Pages variants and their owned SVG assets.");

if (packedSchemaFile && packedManifestFile) {
  const packedSchema = read(packedSchemaFile);
  const manifest = read(packedManifestFile);
  const checkManifest = ajv.compile({ $defs: packedSchema.$defs, $ref: "#/$defs/PackedManifestV1" });
  if (!checkManifest(manifest)) throw Error(JSON.stringify(checkManifest.errors));
  if (manifest.files.length !== 0) throw Error("Direct delivery expects an empty split-file index");
  console.log("Ajv validated the direct-delivery declaration.");
}
