import { join } from "node:path";
import { buildPrototypeWasm, writeWasmDirectoryReceipt } from "./pdf-wasm-build.ts";

/** 🪐️ Builds a connected playground component on the warmed prototype lane and records its directory. */
const plugin = process.argv[2] ?? "space";
if (plugin !== "space" && plugin !== "stdio") throw new Error("Select the Space host or Stdio dependency");
const directory = await buildPrototypeWasm([`semio-hub-${plugin}-component`]);
await writeWasmDirectoryReceipt(join(import.meta.dir, "🗑️generated", `connected-${plugin}-wasm-dir.txt`), directory);
