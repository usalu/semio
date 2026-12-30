import {test, expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import {readRustSourceClosureV1} from '../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📥️source/🟦️.ts';

const opts = {generated: () => undefined, compilerGenerated: () => undefined};
const cfg = ['target_arch=wasm32', 'target_os=wasi', 'target_env=p2'];

test('live scoped projection resolves through its explicit production path', async () => {
 const rel = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs';
 const read = async (name: string) => { try { return await readFile(name); } catch (error) { if ((error as NodeJS.ErrnoException).code === 'ENOENT') return null; throw error; } };
 expect(await readFile(rel, 'utf8')).toContain('#[path = "📌️scoped/🦀️.rs"]\nmod scoped;');
 const inputs = await readRustSourceClosureV1([resolve(rel)], process.cwd(), cfg, read, opts);
 expect(inputs.some(item => item.path.endsWith('/📌️scoped/🦀️.rs'))).toBe(true);
});

test('missing explicit module is refused and an available leaf is included', async () => {
 const root = resolve('.semio-source-proof');
 const entry = resolve(root, '🪟️projections/🦀️.rs');
 const leaf = resolve(root, '🪟️projections/📌️scoped/🦀️.rs');
 const sources = new Map<string, Uint8Array>([[entry, new TextEncoder().encode('#[path = "📌️scoped/🦀️.rs"]\nmod scoped;\n')]]);
 const read = async (name: string) => sources.get(resolve(name)) ?? null;
 await expect(readRustSourceClosureV1([entry], root, cfg, read, opts)).rejects.toThrow();
 sources.set(leaf, new TextEncoder().encode('pub fn admitted() {}\n'));
 const inputs = await readRustSourceClosureV1([entry], root, cfg, read, opts);
 using db = new Database(':memory:');
 db.run('CREATE TABLE sources (path TEXT PRIMARY KEY)');
 const insert = db.query('INSERT INTO sources VALUES (?)');
 for (const input of inputs) insert.run(input.path.replaceAll('\\', '/'));
 expect(db.query('SELECT COUNT(*) AS found FROM sources WHERE path = ?').get('🪟️projections/📌️scoped/🦀️.rs')).toEqual({found:1});
 expect(inputs).toHaveLength(2);
});
