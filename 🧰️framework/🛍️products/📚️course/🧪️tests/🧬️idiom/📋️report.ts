/** 📋️ Prints the static baseline of the Semio idiom: our violations per file and rule, and where the engines disagree. Usage: `bun 📋️report.ts` (no browser, no dev server).
 *
 * @see ./🟦️.test.ts
 */

import { filesOf, lintScope } from "./🧮️lint";

for (const scope of ["course-css", "site-css", "course-tsx"] as const) {
  const rows = lintScope(scope);
  const total = rows.reduce((sum, [, found]) => sum + found.length, 0);
  console.log(`${scope}: ${total} violations in ${rows.length} of ${filesOf(scope).length} files`);
  for (const [path, found] of rows) console.log(`  ${path}: ${[...Map.groupBy(found, (one) => one.rule)].map(([rule, group]) => `${rule} ${group.length}`).join(", ")}`);
}
