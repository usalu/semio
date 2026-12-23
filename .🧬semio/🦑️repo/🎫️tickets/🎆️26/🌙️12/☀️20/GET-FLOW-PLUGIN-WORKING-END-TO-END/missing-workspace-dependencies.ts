import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** 🧩 Lists workspace dependencies that members inherit but the workspace manifest does not define, and manifest paths that do not exist. */
const root = process.argv[2] ?? "🌎️hub";
const read = (path: string): any => Bun.TOML.parse(readFileSync(path, "utf8"));
const tables = (manifest: any): any[] => [manifest, ...Object.values(manifest.target ?? {})].flatMap((owner: any) => ["dependencies", "dev-dependencies", "build-dependencies"].map((key) => owner[key] ?? {}));
const workspace = read(join(root, "Cargo.toml")).workspace;
const defined = workspace.dependencies ?? {};
const members: string[] = workspace.members.flatMap((member: string) => (member.includes("*") ? [...new Bun.Glob(`${member}/Cargo.toml`).scanSync(root)].map((path) => path.slice(0, -"/Cargo.toml".length)) : [member]));
let missing = 0;
const report = (kind: string, detail: string): void => { missing += 1; console.log(`${kind} ${detail}`); };
for (const member of members) {
  const path = join(root, member, "Cargo.toml");
  if (!existsSync(path)) { report("NO-MANIFEST", path); continue; }
  for (const table of tables(read(path))) for (const [name, value] of Object.entries<any>(table)) if (value?.workspace && !(name in defined)) report("UNDEFINED", `${name} <- ${path}`);
}
for (const [name, value] of Object.entries<any>(defined)) if (value?.path && !existsSync(join(root, value.path, "Cargo.toml"))) report("NO-TARGET", `${name} ${value.path}`);
console.log(`${members.length} members, ${missing} missing`);
