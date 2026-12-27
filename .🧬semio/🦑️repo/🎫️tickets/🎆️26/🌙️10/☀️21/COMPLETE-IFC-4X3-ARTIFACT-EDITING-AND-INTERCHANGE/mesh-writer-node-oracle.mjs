import { createHash } from 'node:crypto';
import { registerHooks } from 'node:module';
import { readFileSync } from 'node:fs';
registerHooks({ load(url, context, next) { if (url.endsWith('.json')) return { format: 'module', source: 'export default ' + readFileSync(new URL(url), 'utf8'), shortCircuit: true }; return next(url, context); } });
globalThis.Bun = { CryptoHasher: class { constructor(algorithm) { this.hash = createHash(algorithm); } update(data) { this.hash.update(data); return this; } digest(format) { return this.hash.digest(format); } } };
await import(process.env.MESH_WORDS ? './mesh-writer-words.ts' : './mesh-writer-baseline.ts');
