import { join } from "node:path";
import { buildPrototypeWasm, runPdfCargo, writeWasmDirectoryReceipt } from "./pdf-wasm-build.ts";

/** 🏗️ Checks the committed native descriptor and builds the PDF components through the repository Cargo ingress gate.
 * Usage: `bun rebuild-pdf-wasm.ts [--components-only|--editor-only]` from the workspace root. */
const editorOnly = process.argv[2] === "--editor-only";
const componentsOnly = editorOnly || process.argv[2] === "--components-only";
if (process.argv.length > 3 || (process.argv[2] && !componentsOnly)) throw new Error("Expected --components-only, --editor-only or no arguments");
const packages = (editorOnly ? ["1-7-editors"] : ["1-4", "1-7-editors", "1-7-viewers"]).map(id => `semio-hub-stdio-pdf-${id}-component`);
if (!componentsOnly) await runPdfCargo("test", ["-p", "semio-hub-stdio-pdf", "--test", "committed_descriptor"]);
const directory = await buildPrototypeWasm(packages);
if (!editorOnly) await writeWasmDirectoryReceipt(join(import.meta.dir, "🗑️generated", "wasm-dir.txt"), directory);
console.log(`Wasm directory: ${directory}`);
