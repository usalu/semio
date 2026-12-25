/** ♿️ Every endless pulse in a shipped element stops for a viewer who asked for reduced motion (WCAG 2.3.3). */
import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";

const roots = ["../../🧱️elements", "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"].map((root) => resolve(__dirname, root));

const sources = (directory: string): string[] =>
  readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    if (entry.isDirectory()) return ["node_modules", "📖️stories", "🧪️tests", "target"].includes(entry.name) ? [] : sources(resolve(directory, entry.name));
    return /\.tsx?$/u.test(entry.name) && !/\.(test|story)\./u.test(entry.name) ? [resolve(directory, entry.name)] : [];
  });

it("guards every animate-pulse by the motion preference", () => {
  const unguarded = roots.flatMap(sources).flatMap((file) =>
    readFileSync(file, "utf8")
      .split("\n")
      .filter((line) => /(?<!motion-safe:)animate-pulse/u.test(line) && !line.includes("motion-reduce:animate-none"))
      .map((line) => `${file}: ${line.trim()}`),
  );
  expect(unguarded).toEqual([]);
});
