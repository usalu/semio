import { join } from "node:path";
import { mkdir } from "node:fs/promises";
import { buildPrototypeWasm, writeWasmDirectoryReceipt } from "./pdf-wasm-build.ts";

/** 🛂️ Builds the PDF plugin and shards together, emits and settles the descriptor pair, then records the verified WASM directory.
 * Usage: `bun describe-pdf-plugin.ts [--connected|--connected-prerequisites]` from the workspace root. */
const root = process.cwd(), ticket = import.meta.dir, generated = join(ticket, "🗑️generated");
const mode = process.argv[2];
if (process.argv.length > 3 || (mode !== undefined && mode !== "--connected" && mode !== "--connected-prerequisites")) throw new Error("Expected no argument, --connected or --connected-prerequisites");
const prerequisiteIds = ["space", "stdio"];
const linked = mode === undefined ? [] : prerequisiteIds;
const emitter = join(root, ".cache/b/p/m/browser/prototype/tools/descriptor-emitter", process.platform, process.platform === "win32" ? "semio-plugin-describe.exe" : "semio-plugin-describe");
const described = join(generated, "stdio-pdf-described");
const pdfIds = ["stdio-pdf", "stdio-pdf-1-4", "stdio-pdf-1-7-editors", "stdio-pdf-1-7-viewers"];
const ids = mode === "--connected-prerequisites" ? prerequisiteIds : [...pdfIds, ...linked];
const wasmDirectory = await buildPrototypeWasm(ids.map(id => `semio-hub-${id}-component`));

async function run(command: string[]) {
  const child = Bun.spawn(command, { cwd: root, stdin: "ignore", stdout: "inherit", stderr: "inherit" });
  const cancel = (name: NodeJS.Signals) => { child.kill(name); };
  process.on("SIGINT", cancel).on("SIGTERM", cancel);
  try {
    const status = await child.exited;
    if (status !== 0) throw new Error(`${command.join(" ")} exited with ${status}`);
  } finally {
    process.off("SIGINT", cancel).off("SIGTERM", cancel);
  }
}

if (mode !== "--connected-prerequisites") {
  await mkdir(described, { recursive: true });
  await run([emitter, "describe", join(wasmDirectory, "semio_hub_stdio_pdf_component.wasm"), "--out", described]);
  await run([process.execPath, join(ticket, "settle-pdf-descriptor.ts"), described]);
  await writeWasmDirectoryReceipt(join(generated, "wasm-dir.txt"), wasmDirectory);
}
await Promise.all(linked.map(id => writeWasmDirectoryReceipt(join(generated, `connected-${id}-wasm-dir.txt`), wasmDirectory)));
console.log(`Wasm directory: ${wasmDirectory}`);
