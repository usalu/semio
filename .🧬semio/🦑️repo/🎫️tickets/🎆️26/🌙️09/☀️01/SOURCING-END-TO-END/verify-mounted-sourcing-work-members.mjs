import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve(process.argv[2] ?? ".");
const framework = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command";
const curation = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any";
const traitPath = `${framework}/🔖️checkpoint-and-work-contract/🦀️.rs`;
const mounted = [
  [`${curation}/👁️viewer/🧵️geometry/🦀️.rs`, "GeometryWork"],
  [`${curation}/✏️editor/🧰️retained-commands/🧵️stock-work/🦀️.rs`, "StockFromCatalogueWork"],
];

function methods(path, declaration) {
  const lines = readFileSync(resolve(root, path), "utf8").split("\n");
  const start = lines.findIndex(line => line.startsWith(declaration));
  const stop = lines.findIndex((line, index) => index > start && line.trimEnd() === "}");
  if (start < 0 || stop < 0) throw new Error(`Missing source declaration in ${path}`);
  const members = lines.slice(start + 1, stop).flatMap((line, index) => {
    const name = /^    fn ([A-Za-z_][A-Za-z_0-9]*)/u.exec(line)?.[1];
    return name ? [{ name, line: start + index + 2 }] : [];
  });
  if (!members.length) throw new Error(`No direct methods found in ${path}`);
  return members;
}

const allowed = new Set(methods(traitPath, "pub trait ArtifactCommandWork<").map(member => member.name));
const implementations = mounted.map(([path, name]) => ({
  path,
  missing: methods(path, `impl ArtifactCommandWork<App> for ${name} {`).filter(member => !allowed.has(member.name)),
}));
console.log(JSON.stringify({ root, traitPath, implementations }, null, 2));
if (implementations.some(row => row.missing.length)) process.exitCode = 1;
