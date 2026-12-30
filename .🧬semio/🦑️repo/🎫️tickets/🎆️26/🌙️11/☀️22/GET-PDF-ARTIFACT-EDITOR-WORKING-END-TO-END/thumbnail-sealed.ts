import { join } from 'node:path';
import { mkdir, writeFile } from 'node:fs/promises';
import { servePagesStatic } from './serve-pages-static.ts';
import { verifySiteSeal } from './static-site-seal.mjs';
import { selectThumbnailSite } from './thumbnail-selection.mjs';

const generated = join(import.meta.dir, '🗑️generated');
const args = process.argv.slice(2);
if (args.length !== 0 && args.length !== 4) throw new Error('Provide candidate, seal filename, capture SHA-256 and fresh output name together');
const selected = await selectThumbnailSite(generated, args.length ? { candidate: args[0], sealName: args[1], capture: args[2], output: args[3] } : {});
const { site, seal, capture, output, outputPath } = selected;
await mkdir(outputPath, { recursive: false });
await writeFile(join(outputPath, 'seal-before.json'), JSON.stringify(selected.verified, null, 2));
const server = await servePagesStatic(site);
let code = 1;
try {
  const child = Bun.spawn(['repo', 'capacity', 'run', '--memory=1400', '--', 'repo', 'tools', 'exec', '--light', 'bun', '--', join(import.meta.dir, 'thumbnail-journey.ts'), 'en', 'de'], { env: { ...process.env, PDF_PANE_URL: server.url.href, PDF_JOURNEY_OUT: `${output}/browser`, PDF_ACCEPTANCE_PYTHON: join(generated, 'oracle-venv/bin/python') }, stdout: 'inherit', stderr: 'inherit' });
  code = await child.exited;
} finally {
  server.stop(true);
  const after = await verifySiteSeal(site, capture, seal);
  await writeFile(join(outputPath, 'seal-after.json'), JSON.stringify(after, null, 2));
}
process.exitCode = code;
