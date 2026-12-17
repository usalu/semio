import { execFileSync } from "node:child_process"
import { readFileSync, readdirSync } from "node:fs"
import { join } from "node:path"
import { parse } from "smol-toml"

const paths = execFileSync("rg", ["--files", "-g", "Cargo.toml", "🌎️hub", "🧰️framework", "✏️s"], { encoding: "utf8" }).trim().split("\n")
const inherited = parse(readFileSync("🌎️hub/Cargo.toml", "utf8")).workspace.dependencies
const manifests = new Map()
for (const path of paths) {
 const data = parse(readFileSync(path, "utf8"))
 if (!data.package?.name) continue
 const tables = [data.dependencies, data["build-dependencies"]]
 for (const [target, table] of Object.entries(data.target ?? {})) {
  if (target === "wasm32-wasip2" || (target.includes("target_arch") && target.includes("wasm32") && !target.includes("not("))) {
   tables.push(table.dependencies, table["build-dependencies"])
  }
 }
 const dependencies = new Set()
 for (const table of tables) {
  for (const [name, value] of Object.entries(table ?? {})) {
   dependencies.add((value.workspace ? inherited[name]?.package : value.package) ?? name)
  }
 }
 manifests.set(data.package.name, { dependencies, component: data.package.metadata?.semio?.["component-kind"] === "plugin" })
}

function closure(root) {
 const reached = new Set()
 const pending = [root]
 while (pending.length) {
  const name = pending.pop()
  if (reached.has(name) || !manifests.has(name)) continue
  reached.add(name)
  pending.push(...manifests.get(name).dependencies)
 }
 return reached
}

const compiled = new Set(readdirSync(join(import.meta.dirname, "🗑️generated", "coverage-wasm-target", "b", "wasm32-wasip2", "debug", "build")))
const note = closure("semio-hub-note-component")
const targets = []
for (const [root, data] of manifests) {
 if (!data.component) continue
 const scope = closure(root)
 targets.push({ root, total: scope.size, afterNote: [...scope].filter(name => !compiled.has(name) && !note.has(name)).length })
}
targets.sort((a, b) => a.afterNote - b.afterNote || a.total - b.total)
const estimates = ["semio-hub-gis-component", "semio-hub-stdio-text-component", "semio-hub-wfc-component"]
console.log(JSON.stringify({
 note: { estimated: note.size, withoutBuildDir: [...note].filter(name => !compiled.has(name)).length },
 shortest: targets.slice(0, 10),
 selected: targets.filter(target => estimates.includes(target.root)),
}))
