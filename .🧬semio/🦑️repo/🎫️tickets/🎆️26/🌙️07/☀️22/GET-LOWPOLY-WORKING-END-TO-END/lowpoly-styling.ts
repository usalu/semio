/** 🎨️ Writes the generated styling files of the checkout in the current folder from its own schema. Usage: `bun lowpoly-styling.ts` */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join } from "node:path";

const root = process.cwd();
const { generateStylingArtifacts } = await import(join(root, "🧰️framework/🔨️modules/🖱️ui/🎨️styling/📽️projection/🟦️.ts"));
let count = 0;
generateStylingArtifacts((path: string, content: string) => {
  const target = isAbsolute(path) ? path : join(root, path);
  if (!target.startsWith(`${root}/`)) throw Error(`styling target outside the checkout: ${target}`);
  mkdirSync(dirname(target), { recursive: true });
  writeFileSync(target, content);
  count++;
});
console.log(`wrote ${count} styling files`);
