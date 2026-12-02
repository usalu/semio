import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = process.cwd();
const source = join(root, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source");
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(join(source, "🟦️.ts"));
const { mergeCargoCfgFeaturesV1, cargoSourceBoundaryExcessV1 } = await import(join(source, "🎟️admission/🟦️.ts"));
const graph = await Bun.file(process.argv[2]!).json();
const compiler = await Bun.file(process.argv[3]!).json();
const wasip2 = process.argv.includes("--wasm");
const hostOs = { darwin: "macos", linux: "linux", win32: "windows" }[process.platform as "darwin" | "linux" | "win32"];
const cfgOutput = Object.values(compiler.outputs as Record<string, { success: boolean; stdout: string }>).find(
    ({ success, stdout }) => success && stdout.includes(wasip2 ? 'target_env="p2"' : `target_os="${hostOs}"`),
);
if (!cfgOutput) throw Error("Captured compiler target configuration is unavailable");
const lines = cfgOutput.stdout.trim().split("\n");
const baseCfg = lines.slice(lines.lastIndexOf("___") + 1).filter(line => line !== "proc_macro");
const analysis = createRustSourceAnalysisV1();
const measured = new Set<string>();
let refused = false;
for (const unit of graph.units) {
    const [identifier, version] = unit.pkg_id.split("#");
    const name = version?.split("@")[0];
    if (!name?.startsWith("semio-os-store-") || !identifier.startsWith("path+file:") || unit.mode !== "build") continue;
    const manifestDirectory = fileURLToPath(identifier.slice("path+".length));
    const manifest = Bun.TOML.parse(await Bun.file(join(manifestDirectory, "Cargo.toml")).text()) as any;
    const boundary = manifest.package?.metadata?.semio?.["rust-source-boundary"];
    if (!boundary) continue;
    const key = JSON.stringify([manifestDirectory, unit.target.src_path, unit.features]);
    if (measured.has(key)) continue;
    measured.add(key);
    const files = new Map<string, number>();
    const cfg = mergeCargoCfgFeaturesV1(baseCfg, unit.features);
    const inputs = await readRustSourceClosureV1([resolve(unit.target.src_path)], root, cfg, async (path: string) => {
        const file = Bun.file(path);
        if (!(await file.exists())) return null;
        const bytes = new Uint8Array(await file.arrayBuffer());
        files.set(path, bytes.byteLength);
        return bytes;
    }, { manifestDirectory, generated: () => undefined }, analysis);
    const observed = { files: files.size, bytes: [...files.values()].reduce((sum, size) => sum + size, 0), lines: inputs.reduce((sum: number, input: { activeLines: number }) => sum + input.activeLines, 0) };
    const excess = cargoSourceBoundaryExcessV1({ version: 1, ...boundary }, observed);
    refused ||= excess.length > 0;
    if (excess.length || observed.bytes * 100 >= boundary.maxSourceBytes * 90 || name === "semio-os-store-canonical-json") {
        console.log(name, observed, "byte headroom", boundary.maxSourceBytes - observed.bytes, excess.join(","));
    }
}
console.log("Advisory Store closures measured", measured.size, "using", wasip2 ? "WASM" : "native host", "cfg");
process.exitCode = Number(refused);
