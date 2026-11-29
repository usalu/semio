import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { runBudgetedTestCommand } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import { testLevelBudgetMs } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";

const SKIPPED = new Set(["node_modules", "target", ".cache"]);
const ORACLE = "🐍️.py";
const FEATURE_RUNNER = /^\s*(?:from|import)\s+semio_repo_test\b/m;

/** 🐍️ Every standalone Python oracle under `root`: a `🧪️tests/<case>/🐍️.py` that is a script, not a feature-runner adapter (those run through their `🥒️.feature`). */
export function standalonePuzzleOracles(root: string): string[] {
  const found: string[] = [];
  const walk = (directory: string, inTests: boolean): void => {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if (SKIPPED.has(entry.name)) continue;
      const path = join(directory, entry.name);
      if (entry.isDirectory()) walk(path, inTests || entry.name === "🧪️tests");
      else if (inTests && entry.name === ORACLE && statSync(path).isFile() && !FEATURE_RUNNER.test(readFileSync(path, "utf8"))) found.push(path);
    }
  };
  walk(root, false);
  return found.sort();
}

/** 🏃️ Runs every standalone oracle of one puzzle artifact with the repo's locked uv interpreter, failing when none exists or any exits non-zero. @see 🧪️tests/🧪️selection-time-travel */
export async function runPuzzleOracles(repoRoot: string, artifactRoot: string): Promise<void> {
  const oracles = standalonePuzzleOracles(artifactRoot);
  if (!oracles.length) throw new Error(`No standalone puzzle oracle found under ${artifactRoot}`);
  const budgetMs = testLevelBudgetMs();
  for (const oracle of oracles) {
    process.stdout.write(`oracle ${relative(repoRoot, oracle)}\n`);
    await runBudgetedTestCommand("uv", ["run", "--locked", "--no-sync", "python", "-I", oracle], { cwd: repoRoot, budgetMs });
  }
}
