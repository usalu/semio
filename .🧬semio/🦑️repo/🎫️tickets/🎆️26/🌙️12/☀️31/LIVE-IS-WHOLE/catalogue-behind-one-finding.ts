/** 🎭️ Renders the plug-in catalogue from live into a scratch folder with one finding of the mutation-domain emoji rule left out in memory, to see what else stops it; live and the rule stay as they are. Usage, from the checkout root: bun catalogue-behind-one-finding.ts <new scratch folder> <word of the path to leave out> */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
const root = resolve(import.meta.dir, "../../../../../../.."), [out, word] = process.argv.slice(2) as [string, string];
Bun.plugin({ name: "one-finding", setup(build) { build.onLoad({ filter: /mutation-owner-rules\/🟦️\.ts$/u }, ({ path }) => {
  const text = readFileSync(path, "utf8"), line = "for (const finding of pathEmojiStatuteFindings(entries, genericEmojiIdentities)) ";
  if (text.split(line).length !== 2) throw Error("the rule reads differently now");
  return { loader: "ts", contents: text.replace(line, line + `if (!finding.path.includes(${JSON.stringify(word)})) `) };
}); } });
const { renderCatalogFiles } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts")), { specificCatalogPublicationV1 } = await import(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"));
const files = Object.entries(renderCatalogFiles(root, undefined, "refuse", specificCatalogPublicationV1((path: string) => readFileSync(join(root, path), "utf8"))).files as Record<string, string>);
for (const [name, text] of files) { mkdirSync(dirname(join(out, name)), { recursive: true }); writeFileSync(join(out, name), text); }
console.log(files.length, "files in", out);
