import { createHash } from 'node:crypto';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { basename, join, relative, resolve, sep } from 'node:path';
import { servePagesStatic } from './serve-pages-static.ts';
import { verifySiteSeal } from './static-site-seal.mjs';
import { readStaticCoreProof } from './static-core-proof.mjs';
import { measure, compare } from './startup-compare.mjs';

const area = resolve(import.meta.dir, '🗑️generated');
const [siteArg, sealArg, proofArg, name, countArg = '3'] = process.argv.slice(2);
const inside = (p: string) => { const r = relative(area, resolve(p)); return !!r && !r.startsWith('..' + sep) && r !== '..' && !r.startsWith(sep); };
if (!siteArg || !sealArg || !proofArg || !name || !/^[a-z0-9][a-z0-9-]{0,40}$/.test(name) || ![siteArg, sealArg, proofArg].every(inside) || !/^[1-9]$/.test(countArg)) throw Error('Usage: sweep-sealed-startup.ts <generated site> <seal> <core proof> <fresh name> [1-9 runs]');
const site = resolve(siteArg), seal = JSON.parse(await readFile(sealArg, 'utf8')), proofBytes = await readFile(proofArg), proof = JSON.parse(proofBytes.toString()), parsed = readStaticCoreProof(proof);
if (seal.site !== basename(site) || seal.captureSha256 !== proof.captureSha256) throw Error('Site, seal and proof identity mismatch');
const output = join(area, name); await mkdir(output);
const hash = (bytes: Uint8Array) => createHash('sha256').update(bytes).digest('hex');
const verify = async () => {
  const snapshot = await verifySiteSeal(site, proof.captureSha256, seal);
  for (const [file, value] of Object.entries(proof.files) as [string, {sha256:string; bytes:number}][]) {
    const data = await readFile(join(site, parsed.directory.slice(1), file));
    if (data.length !== value.bytes || hash(data) !== value.sha256) throw Error('Sealed site core differs from proof');
  }
  return snapshot;
};
const before = await verify();
const baselinePath = join(area, 'r5-routes-2340', 'journey.json');
const baselineBytes = await readFile(baselinePath), baselineJourney = JSON.parse(baselineBytes.toString());
const baselineEvidence = baselineJourney?.[0]?.evidence;
if (baselineJourney?.length !== 1 || baselineJourney[0].pass !== true || !baselineEvidence || !Number.isFinite(baselineEvidence.bootMs) || !Number.isFinite(baselineEvidence.openedMs)) throw Error('Invalid historical baseline');
const baseline = {bootMs: baselineEvidence.bootMs, openedMs: baselineEvidence.openedMs, bootBytes: baselineEvidence.boot.totals.wireBytes, openedBytes: baselineEvidence.opened.totals.wireBytes};
const server = await servePagesStatic(site);
const records = [];
try {
  for (let index = 1; index <= Number(countArg); index++) {
    const runName = name + '/cold-' + index;
    const env = {...process.env, PDF_PANE_URL: server.url.href, PDF_JOURNEY_OUT: runName, PDF_JOURNEY_ENGINE: 'chromium'};
    delete env.PDF_CONNECTED_HUB_URL; delete env.PDF_OFFICIAL_COMPONENT_PROOF; delete env.PDF_OFFICIAL_INSTANCE;
    const child = Bun.spawn(['repo', 'tools', 'exec', '--light', 'bun', '--', join(import.meta.dir, 'sweep-startup-transfer.ts')], { env, stdout: 'pipe', stderr: 'pipe' });
    const [stdout, stderr, status] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    await writeFile(join(output, 'cold-' + index + '.log'), stdout + stderr, {flag: 'wx'});
    if (status !== 0) throw Error('Cold browser sweep failed: ' + index);
    const bytes = await readFile(join(output, 'cold-' + index, 'journey.json'));
    const metrics = measure(JSON.parse(bytes.toString()), proof);
    records.push({journeySha256: hash(bytes), metrics, comparison: compare(metrics, baseline)});
  }
} finally { server.stop(true); }
const after = await verify();
await writeFile(join(output, 'comparison.json'), JSON.stringify({schema:'semio.pdf.startup-comparison/v1', site:basename(site), siteSha256:before.sha256, siteSealVerifiedBeforeAndAfter:before.sha256 === after.sha256, coreProofSha256:hash(proofBytes), captureSha256:proof.captureSha256, baseline:{path:relative(area,baselinePath), journeySha256:hash(baselineBytes), provenance:'Historical supplemental R5/out3 run; not individually bound to a site-seal record.', metrics:baseline}, records}, null, 2) + '\n', {flag:'wx'});
