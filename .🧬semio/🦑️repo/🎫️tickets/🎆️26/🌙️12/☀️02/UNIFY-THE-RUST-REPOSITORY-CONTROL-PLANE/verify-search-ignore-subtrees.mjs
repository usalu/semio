/** 🔎️ Validate neutral ignore examples with minimatch's independent filesystem glob engine. */
import { readFileSync } from "node:fs"
import { minimatch } from "minimatch"

const rows = JSON.parse(readFileSync(process.argv[2], "utf8"))
function ignored(rules, path) {
  let decision = false
  for (const raw of rules) {
    const include = raw.startsWith("!")
    let rule = raw.replace(/^!?\/?/, "")
    if (rule.endsWith("/")) rule += "**"
    if (!rule.includes("/")) rule = "**/" + rule
    if (minimatch(path, rule, { dot: true, nonegate: true })) decision = !include
  }
  return decision
}

for (const row of rows) {
  const values = row.paths.map(path => ignored(row.rules, path))
  if (JSON.stringify(values) !== JSON.stringify(row.ignored) || row.omit && !values.every(Boolean)) {
    throw new Error(JSON.stringify({ row, values }))
  }
}

console.log(JSON.stringify({ suite: "ignored-subtrees", vectors: rows.length, paths: rows.reduce((count, row) => count + row.paths.length, 0) }))
