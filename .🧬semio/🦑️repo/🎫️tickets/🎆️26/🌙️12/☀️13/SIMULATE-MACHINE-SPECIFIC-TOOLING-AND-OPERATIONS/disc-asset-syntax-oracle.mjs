import { readFile } from "node:fs/promises";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/";
const cases = [
  ["🎬️demo/🗣️.dsl.semio", ["bevel angle=tiltAngle", "bevel angle=tiltAngle"]],
  ["🌲️concrete-forest/🗣️.dsl.semio", ["edge-on", "edge-on", "axial"]],
];
for (const [file, expected] of cases) {
  const text = await readFile(root + file, "utf8");
  const actual = [...text.matchAll(/disc-cut diameter=[^\s]+ kerf=[^\s]+\s+([^\n}]+)/g)].map((match) => match[1].trim());
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(file + ": " + JSON.stringify(actual));
}
console.log("Authored disc variants use the parser and printer statement syntax");
