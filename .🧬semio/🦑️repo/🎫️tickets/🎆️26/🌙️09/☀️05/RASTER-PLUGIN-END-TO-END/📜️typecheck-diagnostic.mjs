import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const [cut, ...paths] = process.argv.slice(2);
if (!cut || !paths.length || process.env.SEMIO_SOURCE_SNAPSHOT_USED !== undefined || process.env.SEMIO_NATIVE_TYPECHECK_COMPILER) throw Error("Immutable cut, selected paths and an unrecorded diagnostics-only environment are required");
const root = resolve(cut);
const owner = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts");
const { resolveTypecheckPathsV1, runTypecheckV1, typecheckArgumentsV1 } = await import(pathToFileURL(owner).href);
const options = typecheckArgumentsV1(["--no-importers", "--all-errors", "--", ...paths]);
const touched = resolveTypecheckPathsV1(root, root, paths);
const cacheDirectory = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "typecheck-diagnostic");
const result = await runTypecheckV1(root, touched, options, "en", { cacheDirectory });
process.stdout.write(JSON.stringify(result, null, 2) + "\n");
if (result.status !== "passed") process.exitCode = 1;
