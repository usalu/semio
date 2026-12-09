/** 🔎️ Lists modules whose source the Bun transpiler refuses, such as duplicate bindings, so a half-finished rewrite is found before promotion. */
import { readFileSync } from "node:fs";
for (const file of process.argv.slice(2)) {
  try { new Bun.Transpiler({ loader: file.endsWith(".ts") || file.endsWith(".mts") ? "ts" : "js" }).scan(readFileSync(file, "utf8")); }
  catch (error) { console.log(`${file}: ${String((error as Error).message ?? error).split("\n")[0]}`); }
}
