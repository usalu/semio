import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.cwd();
const base = process.argv[2] === "--retained" ? ".cache/b/r/m/u/sealed/cac4c5bfb79c54da" : "🧰️framework";
const module = await import(join(root, base, "🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🟦️.ts"));
const configuration = JSON.stringify(Bun.TOML.parse(await readFile(join(root, ".cargo/config.toml"), "utf8")));
for (const value of ["threads=0", "share-generics=yes"]) { try { module.admitCargoCompilerFlagsV1(["-Z", value], "rustc"); console.log(JSON.stringify({value,accepted:true})); } catch (error) { console.log(JSON.stringify({value,accepted:false,message:(error as Error).message})); } }
try { module.readCargoCompilerConfigurationV1(configuration); console.log(JSON.stringify({accepted:true})); }
catch (error) { console.log(JSON.stringify({accepted:false, name:(error as Error).name, message:(error as Error).message, code:(error as {code?:string}).code, flag:(error as {flag?:string}).flag, owner:(error as {owner?:string}).owner, path:(error as {path?:string}).path})); }
