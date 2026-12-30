import { lstat, realpath } from 'node:fs/promises';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readStaticRelease } from './static-release-authority.mjs';
import { verifyPngTimingInconclusive } from './png-progress-evidence.mjs';

const [release,site,prefix,...extra] = process.argv.slice(2);
if (extra.length || ![release,site,prefix].every(value=>/^[a-z][a-z0-9-]{0,14}$/u.test(value ?? ''))) {
 throw Error('Expected candidate capture, site, and browser prefix');
}
const parent = fileURLToPath(new URL('.',import.meta.url));
const root = join(parent,'🗑️generated'), name = prefix+'-png-progress';
const output = join(root,name);
if (!(await lstat(root)).isDirectory() || await realpath(root) !== join(await realpath(parent),'🗑️generated') ||
    !(await lstat(output)).isDirectory() || await realpath(output) !== join(await realpath(root),name)) {
 throw Error('Expected the physical candidate PNG evidence directory');
}
const files = {site:join(root,site),capture:join(root,release+'.json'),proof:join(root,release+'-coreproof.json'),seal:join(root,release+'-site-seal.json')};
const before = await readStaticRelease(files);
const evidence = await verifyPngTimingInconclusive(output,files.site,before);
const after = await readStaticRelease(files);
if (before.sha256 !== after.sha256 || before.captureSha256 !== after.captureSha256 || before.component !== after.component) {
 throw Error('Candidate changed while checking PNG timing evidence');
}
console.log(JSON.stringify({release,site,prefix,siteSha256:before.sha256,...evidence}));
