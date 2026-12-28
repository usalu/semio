import { readFile, readdir, stat } from "node:fs/promises";
import { dirname, extname, join, relative, resolve } from "node:path";

const workspace = process.cwd();
const omittedDirectories = new Set([".git", ".cache", "node_modules", "dist", "target", "🧪️tests"]);
const sourceTypes = new Map([
  [".ts", "ts"], [".mts", "ts"], [".cts", "ts"], [".tsx", "tsx"],
  [".js", "js"], [".mjs", "js"], [".cjs", "js"], [".jsx", "jsx"],
] as const);
const scanners = new Map<string, Bun.Transpiler>();
const missing = new Map<string, Set<string>>();
const unreadable = new Map<string, string>();
let scanned = 0;

const display = (path: string) => relative(workspace, path);
async function exists(path: string) {
  try {
    return (await stat(path)).isFile();
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
    throw error;
  }
}

async function scan(path: string, loader: "ts" | "tsx" | "js" | "jsx") {
  let scanner = scanners.get(loader);
  if (!scanner) {
    scanner = new Bun.Transpiler({ loader });
    scanners.set(loader, scanner);
  }
  scanned += 1;
  try {
    const source = await readFile(path, "utf8");
    const code = source.startsWith("#!") ? source.slice(source.indexOf(String.fromCharCode(10)) + 1) : source;
    for (const reference of scanner.scanImports(code)) {
      if (!reference.path.startsWith("./") && !reference.path.startsWith("../")) continue;
      const name = reference.path.split(/[?#]/, 1)[0]!;
      if (!extname(name)) continue;
      const candidate = resolve(dirname(path), name);
      if (await exists(candidate)) continue;
      const id = display(candidate);
      const consumers = missing.get(id) ?? new Set<string>();
      consumers.add(display(path));
      missing.set(id, consumers);
    }
  } catch (error) {
    unreadable.set(display(path), String(error).split(String.fromCharCode(10), 1)[0]!);
  }
}

async function walk(directory: string) {
  const members = await readdir(directory, { withFileTypes: true });
  for (const member of members) {
    const path = join(directory, member.name);
    if (member.isDirectory() && !omittedDirectories.has(member.name)) {
      await walk(path);
      continue;
    }
    const loader = sourceTypes.get(extname(member.name) as Parameters<typeof sourceTypes.get>[0]);
    if (member.isFile() && loader && !/.(?:test|spec|d).[cm]?[tj]sx?$/u.test(member.name)) {
      await scan(path, loader);
    }
  }
}

for (const root of process.argv.slice(2)) await walk(resolve(root));
console.log(JSON.stringify({
  scanned,
  unresolved: [...missing].sort(([a], [b]) => a.localeCompare(b))
    .map(([path, owners]) => ({ path, owners: [...owners].sort() })),
  unreadable: [...unreadable].sort(([a], [b]) => a.localeCompare(b)),
}));
