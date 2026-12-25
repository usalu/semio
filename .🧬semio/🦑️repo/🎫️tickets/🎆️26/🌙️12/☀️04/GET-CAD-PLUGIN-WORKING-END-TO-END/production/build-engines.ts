/** 🕸️ Names, cargo arguments and products-store places of the web engines the CAD shell imports. Called by build-engines.sh and publish-site.sh. */
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const LIVE = process.env.BOOT_LIVE_ROOT!, SOURCE = process.env.BOOT_SOURCE_ROOT ?? LIVE, SAFE = join(homedir(), ".sbc/tools");
const OS = join(LIVE, "🧰️framework/🛍️products/💻️os/🔨️modules"), products = join(LIVE, ".cache/b/p/m");
const E = await import(join(OS, "🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"));
type Delivery = { id: string; packageName: string; sourceOwner: string; root: string; files: readonly string[] };
const deliveries: Delivery[] = [...E.frameworkOsEngineDeliveriesV1(products, { version: 1, mode: "prototype", facet: "renderer" }), ...E.frameworkOsSelectedEngineDeliveriesV1(products, { version: 1, mode: "prototype", variant: "cad" })];
const delivery = (id: string) => deliveries.find(row => row.id === id) ?? (() => { throw Error("Unknown engine " + id); })();
const base = (row: Delivery) => row.files.find(name => name.endsWith(".js"))!.slice(0, -3);
const complete = (root: string, row: Delivery) => row.files.every(name => existsSync(join(root, name))) && existsSync(join(root, "package.json"));
const manifest = (row: Delivery) => join(SOURCE, row.sourceOwner, "../../🧩️component/📦️packages/🦀️rust/Cargo.toml");

/** 🎚️ Prints the NUL-separated release Cargo arguments of one engine crate. */
async function cargoArguments(id: string): Promise<void> {
  const { renderCargoProfileConfigurationV1, cargoProfileInvocationArgumentsV1 } = await import(join(LIVE, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts"));
  const row = delivery(id), name = /^name = "([^"]+)"/mu.exec(readFileSync(manifest(row), "utf8"))![1]!;
  const workspace = row.sourceOwner.startsWith("✏️s") ? "✏️s/Cargo.toml" : "🧰️framework/Cargo.toml";
  const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: "release", target: "wasm32-unknown-unknown", producer: "browser-canvas", operation: "build" }, workspace, "repository");
  process.stdout.write(cargoProfileInvocationArgumentsV1(["build", "--manifest-path", manifest(row), "--lib", "--target", "wasm32-unknown-unknown", "-p", name], rendered).join("\0") + "\0");
}

/** 📦️ Keeps a finished package in the safe folder, with the `package.json` wasm-bindgen does not write. */
function keep(id: string, directory: string): void {
  const row = delivery(id), safe = join(SAFE, "wasm-packages", id);
  mkdirSync(safe, { recursive: true });
  for (const name of row.files) copyFileSync(join(directory, name), join(safe, name));
  writeFileSync(join(safe, "package.json"), JSON.stringify({ name: row.packageName, type: "module", files: row.files, main: base(row) + ".js", module: base(row) + ".js", types: base(row) + ".d.ts" }, null, 2) + "\n");
  console.log(`kept ${id}: ${safe}`);
}

/** 🛟️ Puts every missing engine package and the font seed back into the products store from the safe folder; fails when a copy is missing. */
function restore(): void {
  for (const row of deliveries) {
    if ((process.env.SITE_WITHOUT ?? "").split(",").includes(row.id) || complete(row.root, row)) continue;
    const safe = join(SAFE, "wasm-packages", row.id);
    if (!complete(safe, row)) throw Error(`engine ${row.id} is neither in the products store nor in ${safe}; run build-engines.sh ${row.id}`);
    cpSync(safe, row.root, { recursive: true });
    console.log(`restored engine ${row.id}`);
  }
  const name = "🔤️guestslim-typst-fonts.bin", font = join(products, "infinite/prototype/fonts", name), safe = join(SAFE, "fonts", name);
  if (existsSync(font)) return;
  if (!existsSync(safe)) throw Error("The typst font seed is missing: " + safe);
  mkdirSync(dirname(font), { recursive: true });
  copyFileSync(safe, font);
  console.log("restored the typst font seed");
}

const [command, id, directory] = process.argv.slice(2);
if (command === "cargo-arguments") await cargoArguments(id!);
else if (command === "list") console.log(deliveries.map(row => `${row.id} ${base(row)} ${row.sourceOwner}`).join("\n"));
else if (command === "keep") keep(id!, directory!);
else if (command === "restore") restore();
else throw Error("usage: build-engines.ts cargo-arguments|list|keep|restore");
