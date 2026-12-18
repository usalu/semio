import { dirname, join } from "node:path";
import { lstatSync, realpathSync } from "node:fs";
import { repositoryCacheBudgetV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import { probeNativeDirectoryCaseSensitivityV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import { nativeStorageBackendOfDirectoryV1, selectedNativeStorageDeclarationV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import { nativeRustCaseSelectionV1 } from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🟦️.ts";
import { repositoryProductsBackendSelectionV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
for (const workspace of Bun.argv.slice(2)) {
  const budget = repositoryCacheBudgetV1(workspace);
  for (const id of ["rust", "products"] as const) {
    const { directory } = budget.partitions[id];
    const caseSensitive = probeNativeDirectoryCaseSensitivityV1(dirname(directory));
    const selected = selectedNativeStorageDeclarationV1(nativeRustCaseSelectionV1(id, process.platform, caseSensitive));
    let effective = selected.id;
    try { effective = repositoryProductsBackendSelectionV1(id, directory)?.backend ?? effective; }
    catch (error) { effective = String(error); }
    const found = nativeStorageBackendOfDirectoryV1(directory);
    const backing = join(directory, found.backingFilename);
    console.log(JSON.stringify({ workspace, id, directory, caseSensitive, selected: selected.id, effective, existing: found.id, symbolic: lstatSync(backing).isSymbolicLink(), physical: realpathSync(backing) }));
  }
}
