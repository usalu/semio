/** 🗂️ Runs the build tool's own Cargo workspace discovery and member admission on a tree without building: check-workspace-admission.ts [root] */
const root = process.argv[2] ?? process.cwd();
const cargo = await import(process.cwd() + "/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts");
let failed = 0, members = 0, scopes: readonly { directory: string }[] = [];
try { scopes = cargo.discoverCargoWorkspaces(root); } catch (error) { failed++; console.log("discovery", String((error as Error).message).slice(0, 600)); }
for (const scope of scopes) {
  try { members += cargo.cargoWorkspaceMembers(root, scope).length; } catch (error) { failed++; console.log(scope.directory || ".", String((error as Error).message).slice(0, 600)); }
}
console.log("workspaces", scopes.length, "members", members, "failures", failed);
process.exit(failed ? 1 : 0);
