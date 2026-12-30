/** 🔎️ Read-only production XLSX authored Rust mount scan; cfg is an approximation, not a compiler result. */
import { resolve, dirname, join, relative } from "node:path";
import { createHash } from "node:crypto";
import { rustTokens } from "../../../../../../../🧰️framework/🔨️modules/📚️compiler/📖️syntax/🦀️rust/📦️packages/🟦️typescript/🟦️.ts";
import { readRustSourceClosureV1, createRustSourceAnalysisV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
const root = process.cwd();
const xlsx = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx";
const workspace = Bun.TOML.parse(await Bun.file(join(xlsx, "Cargo.toml")).text()) as any;
const packages = workspace.workspace.members.map((member: string) => join(xlsx, member));
packages.push("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️xlsx-prototype/📦️packages/🦀️rust", "🌎️hub/🧩️compositions/🗄️stdio/🗃️apps/📊️xlsx/📦️packages/🦀️rust", "🌎️hub/🧩️compositions/🗄️stdio/🗃️apps/📊️xlsx/🪪️registration/📦️packages/🦀️rust");
const cfg = ['target_arch="wasm32"', 'target_os="wasi"', 'target_env="p2"', 'target_family="wasm"', 'target_pointer_width="32"', 'target_endian="little"'];
const analysis = createRustSourceAnalysisV1();
const cfgKey = createHash("sha256").update(JSON.stringify(cfg)).digest("hex");
const undeclared = new Map<string, {owner:string; file:string; name:string; line:number}>();
const read = async (path: string) => Bun.file(path).arrayBuffer().then(buffer => new Uint8Array(buffer), () => null);
const failures: { owner: string; detail: string }[] = [], inputs = new Map<string,string>();
for (const owner of packages) {
  const manifestPath = join(owner,"Cargo.toml");
  const file = Bun.file(manifestPath);
  if (!(await file.exists())) { failures.push({ owner, detail: "missing manifest" }); continue; }
  const manifest = Bun.TOML.parse(await file.text()) as any;
  if (!manifest.lib?.path) continue;
  const entry = resolve(owner,manifest.lib.path);
  try {
    const closure = await readRustSourceClosureV1([entry], root, cfg, read, { manifestDirectory: resolve(owner), generated: () => {}, compilerGenerated: () => {} }, analysis, false);
    const dependencyNames = new Set<string>();
    for (const table of [manifest, ...Object.values(manifest.target ?? {})] as any[]) for (const section of ["dependencies", "build-dependencies"]) for (const name of Object.keys(table[section] ?? {})) dependencyNames.add(name.replaceAll("-", "_"));
    const own = String(manifest.package?.name ?? "").replaceAll("-", "_");
    for (const item of closure) {
      inputs.set(item.path,item.digest);
      if (item.kind !== "source") continue;
      const text = analysis.selected(item.digest,cfgKey)?.text;
      if (!text) continue;
      const tokens = rustTokens(text);
      for (let i=0;i+1<tokens.length;i++) {
        const token=tokens[i]!;
        if (!token.text.startsWith("semio_") || tokens[i+1]!.text !== "::" || dependencyNames.has(token.text) || token.text === own) continue;
        const line = text.slice(0, token.start).split("\n").length;
        const key = owner + ":" + item.path + ":" + token.text;
        if (!undeclared.has(key)) undeclared.set(key,{owner,file:item.path,name:token.text,line});
      }
    }
  } catch (error) { failures.push({owner,detail:String(error)}); }
}
const changed: string[] = [];
for (const [path, before] of inputs) { const bytes = await read(resolve(root,path)); if (!bytes || createHash("sha256").update(bytes).digest("hex") !== before) changed.push(path); }
await Bun.write(join(import.meta.dir, "🗑️generated/xlsx-mount-candidates.json"), JSON.stringify({failures,undeclared:[...undeclared.values()],changed},null,2));
console.log(JSON.stringify({profile:"approximate wasm32-wasip2; no feature cfg",manifests:packages.length,inputs:inputs.size,failures,undeclaredCount:undeclared.size,first:[...undeclared.values()].slice(0,20),changed},null,2));
