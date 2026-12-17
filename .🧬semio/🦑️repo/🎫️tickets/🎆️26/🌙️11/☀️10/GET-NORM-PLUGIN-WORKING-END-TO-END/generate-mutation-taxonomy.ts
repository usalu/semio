import { resolve } from "node:path";
const commands = await import(resolve("🌎️hub/🧩️compositions/📕️norm/🧪️tests/🔬️rust-package-commands/🟦️.ts"));
const context = { root: process.cwd(), repoRoot: process.cwd(), invocation: {} };
if (!process.argv.includes("--check")) commands.runMutationLeafTaxonomyGenerateScript(context);
commands.runMutationLeafTaxonomyCheckScript(context);
