import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { declaredExtensionIcons, mappedCodePoints } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🔣️icons/🧪️tests/🪛️utility-icons/🔎️declarations/🟦️.ts";

const root = resolve("✏️s/🔌️plugins/🌊️flow/🧩️extensions");
const mapped = mappedCodePoints(readFileSync("🧰️framework/🔨️modules/🖼️assets/🔤️fonts/😀️noto-emoji/🌐️complete/📖️regular/🔤️outline.ttf"));
const walk = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).flatMap((entry) => ["🧪️tests", "📦️packages", "target"].includes(entry.name) ? [] : entry.isDirectory() ? walk(join(directory, entry.name)) : [join(directory, entry.name)]);
for (const name of readdirSync(root)) {
  if (name.includes(".") || name.includes("tests")) continue;
  for (const file of walk(join(root, name)).filter((path) => path.endsWith(".rs") || path.endsWith("🏷️catalogue/🔣️.json"))) {
    const { emoji } = declaredExtensionIcons(readFileSync(file, "utf8"));
    const missing = emoji.filter((icon) => [...icon].some((char) => !/[\uFE0F\u200D\u20E3]/u.test(char) && !mapped.has(char.codePointAt(0)!)));
    if (missing.length) console.log(file.slice(root.length), missing.join(" "));
  }
}
console.log("free", ["⛔", "🛑", "🟠", "🔘", "🎭", "🧷", "🔳", "⬜", "🔷", "🌓", "➰", "🪟", "🥏", "📎", "🔲", "💠", "🟣", "🔵", "📐", "🪚", "⛓", "🔗", "🤲", "🧩", "⭕", "➕", "🚫", "📊", "↔", "🫳"].filter((icon) => mapped.has(icon.codePointAt(0)!)).join(" "));
