import { createHash } from 'node:crypto';
import { existsSync, lstatSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';

type Package = { name: string; manifest_path: string; dependencies: { path: string | null; kind: string | null }[]; targets: { kind: string[]; src_path: string }[] };
type Metadata = { workspace_root: string; packages: Package[] };
const names: Record<string, string> = { framework_surface: 'semio-framework-surface-component', framework_editor: 'semio-framework-editor-component', framework_os_node_graph: 'semio-os-node-graph-component' };
const manifests = ['🧰️framework/🔨️modules/🗺️surface/🧩️component/📦️packages/🦀️rust/Cargo.toml', '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🧩️component/📦️packages/🦀️rust/Cargo.toml'];
/** 🔎 Hashes a conservative local Cargo package closure and its source trees. */
export function proof(root: string, metadata: Metadata[], name: string, versions: string): string {
  const packages = new Map(metadata.flatMap(m => m.packages).map(p => [resolve(dirname(p.manifest_path)), p]));
  const queue = [...packages.values()].filter(p => p.name === name), seen = new Set<string>(), files = new Set<string>();
  if (queue.length !== 1) throw Error(`Missing or ambiguous package ${name}`);
  const walk = (dir: string) => {
    for (const e of readdirSync(dir, { withFileTypes: true })) {
      if (e.name.startsWith('.') || ['target', 'node_modules', 'dist', 'build', '🗑️generated'].includes(e.name)) continue;
      const p = join(dir, e.name); if (e.isDirectory()) walk(p); else if (e.isFile()) files.add(p);
    }
  };
  while (queue.length) {
    const p = queue.pop()!, dir = resolve(dirname(p.manifest_path)); if (seen.has(dir)) continue; seen.add(dir); files.add(resolve(p.manifest_path));
    for (const t of p.targets) if (t.kind.some(k => ['lib', 'cdylib', 'proc-macro', 'custom-build'].includes(k))) walk(resolve(dirname(t.src_path)));
    for (const d of p.dependencies) if (d.path && d.kind !== 'dev') { const next = packages.get(resolve(d.path)); if (!next) throw Error(`Unresolved local dependency ${d.path}`); queue.push(next); }
  }
  for (const m of metadata) for (const f of ['Cargo.toml', 'Cargo.lock', '.cargo/config.toml', 'rust-toolchain.toml']) { const p = join(m.workspace_root, f); if (existsSync(p) && lstatSync(p).isFile()) files.add(p); }
  const hash = createHash('sha256'); hash.update(versions);
  for (const path of [...files].sort()) { const bytes = readFileSync(path); hash.update(JSON.stringify([relative(root, path), bytes.length])); hash.update(bytes); }
  return hash.digest('hex');
}
/** 🧰 Reads Cargo's local package inventories and the active tools without compiling. */
export function currentProof(root: string, base: string): string {
  if (!names[base]) throw Error(`Unknown renderer ${base}`);
  const metadata = manifests.map(m => { const r = spawnSync('cargo', ['metadata', '--offline', '--no-deps', '--format-version', '1', '--manifest-path', join(root, m)], { cwd: root, encoding: 'utf8', maxBuffer: 128 << 20 }); if (r.status !== 0) throw Error(`Cargo metadata failed: ${r.stderr}`); return JSON.parse(r.stdout) as Metadata; });
  const versions = ['rustc', 'cargo', 'wasm-pack', 'wasm-bindgen'].map(tool => { const r = spawnSync(tool, ['--version'], { encoding: 'utf8' }); if (r.status !== 0) throw Error(`Cannot read ${tool} version`); return r.stdout; }).join('');
  return proof(root, metadata, names[base]!, versions);
}
if (import.meta.main) console.log(currentProof(process.cwd(), process.argv[2]!));
