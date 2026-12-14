import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
const run = spawnSync(resolve('.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python'), [resolve(import.meta.dir, 'verify-first-curved-opening-host.py')], {stdio: 'inherit'});
if (run.status !== 0) throw new Error('IfcOpenShell curved opening oracle failed: ' + run.status);
