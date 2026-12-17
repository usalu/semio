import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any");
const snapshot = await import(`${root}/🧬️schema/📸️snapshot/🟦️.ts`);
const mutation = await import(`${root}/🧬️schema/🧬️mutations/🟦️.ts`);
const diff = await import(`${root}/🧬️schema/🔺️diff/🟦️.ts`);
const counts = new Map<string, number>();
const differences = (left: unknown, right: unknown, path = "$"): void => {
  if (left === null || right === null || typeof left !== "object" || typeof right !== "object") return;
  const keys = Object.keys(left);
  const actual = Object.keys(right);
  if (keys.join("\0") !== actual.join("\0")) {
    const key = `${path.replace(/\.\d+/g, ".#")}: ${keys.join(",")} -> ${actual.join(",")}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  for (const key of keys) differences((left as Record<string, unknown>)[key], (right as Record<string, unknown>)[key], `${path}.${key}`);
};
const scan = (directory: string): void => {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const path = `${directory}/${entry.name}`;
    if (entry.isDirectory()) scan(path);
    else {
      const read = /\.(before|after)\.json$/.test(path) ? snapshot.parseIso16757Snapshot : /\.mutation\.json$/.test(path) ? mutation.parseIso16757Mutation : /\.diff\.json$/.test(path) ? diff.parseIso16757Diff : undefined;
      if (!read) continue;
      const value = JSON.parse(readFileSync(path, "utf8"));
      try { differences(value, read(value)); } catch {}
    }
  }
};
scan(`${root}/🧪️tests/🧫️fixtures/🧬️mutations`);
console.log([...counts.entries()]);
