import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { basename, dirname, join, resolve, sep } from 'node:path';
import { parseComponentReceiptV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts';

type Target = { id: string; directory: string; route: string };
const targets: Target[] = [
  { id: 'process', directory: '🏭️process', route: '/🔌️plugin-modules/🏭️process/' },
  { id: 'process-extension-concrete', directory: '🏙️process-extension-concrete', route: '/🧩️extension-modules/🏙️process-extension-concrete/' },
  { id: 'process-extension-metal', directory: '🔩️process-extension-metal', route: '/🧩️extension-modules/🔩️process-extension-metal/' },
  { id: 'process-extension-robotic', directory: '🤖️process-extension-robotic', route: '/🧩️extension-modules/🤖️process-extension-robotic/' },
  { id: 'process-extension-wood', directory: '🪓️process-extension-wood', route: '/🧩️extension-modules/🪓️process-extension-wood/' },
];
export function validateWarmHashes(value: unknown): Record<string, string> {
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw Error('warm hash map must be an object');
  const map = value as Record<string, unknown>, ids = targets.map(target => target.id);
  if (Object.keys(map).length !== ids.length || ids.some(id => typeof map[id] !== 'string' || !/^[a-f0-9]{64}$/.test(map[id] as string))) throw Error('warm hash map must contain exactly the five plugin raw SHA-256 values');
  return map as Record<string, string>;
}
const sha = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');
async function fetchHash(url: URL, max: number, collect = false) {
  const response = await fetch(url, { redirect: 'error' });
  if (!response.ok || !response.body) throw Error('HTTP ' + response.status + ' ' + url);
  const hash = createHash('sha256'); let size = 0; const chunks: Uint8Array[] = [];
  for await (const chunk of response.body) { size += chunk.length; if (size > max) throw Error('response exceeds expected size: ' + url); hash.update(chunk); if (collect) chunks.push(chunk); }
  return { hash: hash.digest('hex'), size, bytes: collect ? Buffer.concat(chunks) : undefined };
}
export async function verify({ cut, origin, targets: selected = targets, expectedHashes }: { cut: string; origin: string; targets?: Target[]; expectedHashes?: Record<string, string> }) {
  const modules = join(cut, 'browser/prototype/modules');
  const records = [];
  for (const target of selected) {
    const directory = join(modules, target.directory);
    const receiptBytes = await readFile(join(directory, '🧾️receipt.json'));
    const receipt = parseComponentReceiptV1(receiptBytes.toString('utf8'));
    if (receipt.pluginId !== target.id || receipt.packageId !== 'semio:' + target.id || receipt.profile !== 'prototype') throw Error('receipt identity mismatch: ' + target.id);
    const manifest = JSON.parse(await readFile(join(directory, '🧾️transpile.json'), 'utf8'));
    if (manifest.version !== 1 || manifest.profile !== 'prototype' || manifest.componentReceiptSha256 !== sha(receiptBytes) || manifest.rawComponentSha256 !== receipt.wasmSha256 || manifest.transpile?.key?.inputs?.component !== manifest.strippedComponentSha256 || !/^[a-f0-9]{64}$/.test(manifest.strippedComponentSha256) || !Array.isArray(manifest.transpile?.files) || !Array.isArray(manifest.optimized) || manifest.optimized.length) throw Error('manifest binding mismatch: ' + target.id);
    if (expectedHashes && expectedHashes[target.id] !== receipt.wasmSha256) throw Error('warm raw hash mismatch: ' + target.id);
    records.push({ target, receiptBytes, manifest });
  }
  for (const { target, receiptBytes, manifest } of records) {
    const base = new URL(target.route, origin);
    const servedReceipt = await fetchHash(new URL('🧾️receipt.json', base), receiptBytes.length, true);
    if (!servedReceipt.bytes?.equals(receiptBytes)) throw Error('served receipt mismatch: ' + target.id);
    const files = manifest.transpile.files.filter((file: any) => typeof file.path === 'string' && file.path.endsWith('.wasm'));
    if (!files.length) throw Error('no core Wasm files: ' + target.id);
    const names = new Set<string>();
    for (const file of files) {
      if (!/^[a-f0-9]{64}$/.test(file.sha256) || !Number.isSafeInteger(file.bytes) || file.bytes <= 0 || file.path.startsWith('/') || file.path.split('/').some((part: string) => !part || part === '.' || part === '..') || names.has(file.path)) throw Error('invalid Wasm entry: ' + target.id);
      names.add(file.path);
      const url = new URL(file.path.split('/').map(encodeURIComponent).join('/'), base);
      const result = await fetchHash(url, file.bytes);
      if (result.size !== file.bytes || result.hash !== file.sha256) throw Error('served Wasm mismatch: ' + url);
    }
    console.log(target.id + ': receipt and ' + files.length + ' core Wasm files verified');
  }
}
if (import.meta.main) {
  const args = process.argv.slice(2);
  if (args[0] === '--warm') {
    const [, products, expectedFile, origin, ...extra] = args;
    if (!products || !expectedFile || !origin || extra.length || !pathIsManagedProducts(products)) throw Error('usage: repo <script> --warm <managed b/p/m> <independent hashes.json> <browser origin>');
    const absolute = resolve(products), map = resolve(expectedFile);
    if (map === absolute || map.startsWith(absolute + sep)) throw Error('expected hashes must be independent of the warm products directory');
    const expectedHashes = validateWarmHashes(JSON.parse(await readFile(map, 'utf8')));
    await verify({ cut: absolute, origin, expectedHashes });
  } else {
    const [cut, origin, ...extra] = args;
    if (!cut || !origin || extra.length || !/^[a-f0-9]{64}$/.test(basename(resolve(cut))) || basename(dirname(resolve(cut))) !== 'c') throw Error('usage: repo <script> <managed products/c/<digest>> <browser origin>');
    await verify({ cut: resolve(cut), origin });
  }
}
function pathIsManagedProducts(value: string): boolean {
  const p = resolve(value);
  return basename(p) === 'm' && basename(dirname(p)) === 'p' && basename(dirname(dirname(p))) === 'b';
}
