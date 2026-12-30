/** 🚫️ `gesture`, `commit` and `abort` drive the scrub tool, `typing` and `typingCommit` the typing tool: an action that names one of them for something else has its edit
 * held until a commit that never comes. No plugin command declares them as such an argument. */
import { expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const RESERVED: Readonly<Record<string, string>> = { gesture: "string", abort: "string", commit: "boolean", typing: "string", typingCommit: "string" };
const SKIPPED = new Set(["node_modules", "target", "🤖️generated", "🧪️tests", "🧫️fixtures"]);

export function reservedDeclarations(plugins: string): string[] {
  const found: string[] = [];
  const walk = (directory: string): void => {
    for (const name of readdirSync(directory)) {
      if (SKIPPED.has(name)) continue;
      const path = join(directory, name);
      if (statSync(path).isDirectory()) walk(path);
      else if (!path.includes("🎮️commands")) continue;
      else if (path.includes("🧬️schema") && name.endsWith(".json")) {
        const properties = (JSON.parse(readFileSync(path, "utf8")) as { properties?: Record<string, { type?: string }> }).properties ?? {};
        for (const [key, type] of Object.entries(RESERVED)) if (properties[key]?.type === type) found.push(`${path}: ${key}`);
      } else if (name === "🦀️.rs") {
        for (const match of readFileSync(path, "utf8").matchAll(/pub (gesture|abort|typing|typing_commit)\s*:\s*(?:Option<)?String\b|pub (commit)\s*:\s*(?:Option<)?bool\b/g)) found.push(`${path}: ${match[1] ?? match[2]}`);
      }
    }
  };
  walk(plugins);
  return found;
}

test("no plugin command declares a scrub or typing argument", () => {
  expect(reservedDeclarations(resolve(import.meta.dirname, "../../../../..", "✏️s/🔌️plugins"))).toEqual([]);
});
