/** 🔎 Reports local TypeScript syntax failures in the pending Play browser source roots. */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const transpilers = {
  ts: new Bun.Transpiler({ loader: "ts" }),
  tsx: new Bun.Transpiler({ loader: "tsx" }),
};
let failures = 0;
for (const root of process.argv.slice(2)) {
  let checked = 0;
  let errors = 0;
  let warnings = 0;
  for (const relative of new Bun.Glob("**/*.{ts,tsx}").scanSync({ cwd: root, onlyFiles: true })) {
    if (relative.split("/").some(part => part === "node_modules" || part === "dist" || part.includes("🧪️tests"))) continue;
    const loader = relative.endsWith(".tsx") ? "tsx" : "ts";
    const path = join(root, relative);
    checked += 1;
    try {
      transpilers[loader].transformSync(readFileSync(path, "utf8"));
    } catch (error) {
      const diagnostics = error instanceof AggregateError ? error.errors : [error];
      for (const diagnostic of diagnostics) {
        if (diagnostic?.level === "warning" || String(diagnostic).includes("prop after a {...spread} is deprecated in JSX.")) {
          warnings += 1;
          continue;
        }
        errors += 1;
        console.log(path, String(diagnostic).slice(0, 240));
      }
    }
  }
  failures += errors;
  console.log(root, checked, "examined,", errors, "errors,", warnings, "warnings");
}

if (failures > 0) process.exitCode = 1;
