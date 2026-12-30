import { lstat, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { verifySiteSeal } from './static-site-seal.mjs';

const name = value => typeof value === 'string' && /^[a-zA-Z0-9][a-zA-Z0-9._-]{0,63}$/u.test(value) && value !== '.' && value !== '..';
const hash = value => typeof value === 'string' && /^[0-9a-f]{64}$/u.test(value);

/** 🧷 Selects one named generated site and independently specified capture identity. */
export async function selectThumbnailSite(generated, options = {}) {
  const { candidate = 'out3', sealName = 'rel5-site-seal.json', capture = 'd46b6b1111fe3cfa642c4fc402800d73a822bf5b2b70cf95f6072a51b5ce32dd', output = 'thumbnail-witness' } = options;
  if (![candidate, sealName, output].every(name) || !sealName.endsWith('.json') || !output.startsWith('thumbnail-') || candidate === output || sealName === output || !hash(capture)) throw new Error('Invalid candidate, seal, capture identity or output name');
  const site = join(generated, candidate), sealPath = join(generated, sealName), outputPath = join(generated, output);
  if (!(await lstat(site)).isDirectory() || !(await lstat(sealPath)).isFile()) throw new Error('Candidate and seal must be physical generated entries');
  try { await lstat(outputPath); throw new Error('Output already exists'); } catch (error) { if (error.code !== 'ENOENT') throw error; }
  const seal = JSON.parse(await readFile(sealPath, 'utf8'));
  if (seal.site !== candidate) throw new Error('Seal names a different candidate');
  const verified = await verifySiteSeal(site, capture, seal);
  return { candidate, capture, site, seal, output, outputPath, verified };
}
