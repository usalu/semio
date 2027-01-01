import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { requireCargoMembersArrivedV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import { readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = process.cwd();
const manifest = "🌎️hub/Cargo.toml";
const cargoWorkspace = (() => {
  const identity = { entry: manifest, target: "cargo-workspace-members" };
  try {
    requireCargoMembersArrivedV1(root, manifest);
    return { ...identity, ready: true };
  } catch (error) {
    return { ...identity, ready: false, error: String(error) };
  }
})();
const store = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store";
const roots = [
  `${store}/🔗️backbone/🦀️.rs`,
  `${store}/⚙️engine/📥️lifted/🏪️store/🦀️.rs`,
];
const wasi = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"'];
const rustArchitectures: Partial<Record<string, string>> = { arm64: "aarch64", x64: "x86_64", ia32: "x86" };
const rustSystems: Partial<Record<string, string>> = { darwin: "macos", win32: "windows" };
const hostArch = rustArchitectures[process.arch] ?? process.arch;
const hostOs = rustSystems[process.platform] ?? process.platform;
const hostFamily = hostOs === "windows" ? "windows" : "unix";
const hostEnv = hostOs === "windows" ? "msvc" : hostOs === "linux" ? "gnu" : "";
const native = [
  hostFamily, `target_arch="${hostArch}"`, `target_os="${hostOs}"`,
  `target_env="${hostEnv}"`, `target_family="${hostFamily}"`,
];
const archive = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🦀️.rs";
const checks = [
  ...roots.map(entry => ({ entry, target: "wasm32-wasip2", cfg: wasi })),
  { entry: archive, target: "wasm32-wasip2", cfg: wasi },
  { entry: archive, target: `${hostArch}-${hostOs}`, cfg: native },
];
const read = async (path: string) => {
  const file = Bun.file(path);
  return await file.exists() ? new Uint8Array(await file.arrayBuffer()) : null;
};
const results = await Promise.all(checks.map(async ({ entry, target, cfg }) => {
  try {
    const sources = await readRustSourceClosureV1([entry], root, cfg, read, undefined, undefined, false);
    return { entry, target, ready: true, sourceFiles: sources.length };
  } catch (error) {
    return { entry, target, ready: false, error: String(error) };
  }
}));
const browserChannel = "🧰️framework/🔨️modules/🧾️app-channel";
const browserModules = [
  `${browserChannel}/🧮️replay-coverage/client.ts`,
  `${browserChannel}/📜️replay-coverage-wire/🟦️.ts`,
];
const browser = await Promise.all(browserModules.map(async (entry) => {
  const ready = await Bun.file(entry).exists();
  return { entry, target: "browser", ready, ...(!ready ? { error: "Missing imported module" } : {}) };
}));
const descriptorsOnly = process.argv.includes("--descriptors-only");
if (!descriptorsOnly && browser.every(result => result.ready)) {
  const entry = `${browserChannel}/🟦️.ts`;
  try {
    const facade = await import(pathToFileURL(resolve(root, entry)).href);
    if (typeof facade.AppChannelClient !== "function") throw Error("AppChannelClient export missing");
    browser.push({ entry, target: "browser-import", ready: true });
  } catch (error) {
    browser.push({ entry, target: "browser-import", ready: false, error: String(error) });
  }
}
const descriptorPreflight = [cargoWorkspace, ...results];
const preflight = [...descriptorPreflight, ...browser];
console.log(JSON.stringify(preflight, null, 2));
if ((descriptorsOnly ? descriptorPreflight : preflight).some(result => !result.ready)) process.exitCode = 1;
