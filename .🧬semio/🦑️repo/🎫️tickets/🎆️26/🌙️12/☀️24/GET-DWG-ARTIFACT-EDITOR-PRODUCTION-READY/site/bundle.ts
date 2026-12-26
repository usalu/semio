/** 🧶️ Bundles the DWG site in the copy with Vite and the variant's own config; an earlier distribution is moved aside. `--check` only imports the config's whole module graph. `repo <this file> <copy> <variant> [--check]` */
import { existsSync, readFileSync, renameSync } from "node:fs";
import { join, resolve, sep } from "node:path";

const [copyArgument, variant] = process.argv.slice(2), check = process.argv.includes("--check");
const copy = resolve(copyArgument!), contribution = JSON.parse(readFileSync(join(copy, "✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧬️schema/🔣️.json"), "utf8"));
Object.assign(process.env, { SEMIO_PLUGIN: variant, SEMIO_RENDERER: "react", SEMIO_BUILD_MODE: "release", SEMIO_STATIC_SITE: "1", S_DATA_DIR: "/semio", SEMIO_LANGUAGE: "en" });
process.env.SEMIO_PLUGIN_CATALOG ??= join(copy, ".cache/b/p/m/browser/release/sessions", variant!);
delete process.env.SEMIO_BRAND;
process.chdir(copy);
const config = join(copy, contribution.viteConfig), vite = await import(join(copy, "node_modules/vite/dist/node/index.js"));
if (check) { await import(config); console.log("vite config imports"); process.exit(0); }

const loaded = await vite.loadConfigFromFile({ command: "build", mode: "release" }, config, copy, "info", undefined, "native");
const output = resolve(loaded.config.root, loaded.config.build.outDir);
if (!output.startsWith(copy + sep)) throw Error(`output outside the copy: ${output}`);
if (existsSync(output)) renameSync(output, `${output}.previous-${Date.now()}`);
await vite.build({ configFile: config, configLoader: "native", mode: "release" });
console.log(`distribution: ${output}`);
