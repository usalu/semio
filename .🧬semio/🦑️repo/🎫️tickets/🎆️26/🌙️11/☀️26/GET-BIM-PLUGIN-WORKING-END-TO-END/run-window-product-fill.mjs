import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
const python = resolve('.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python');
const run = spawnSync(python, [resolve(import.meta.dir, 'verify-window-product-fill.py')], {stdio: 'inherit'});
if (run.status !== 0) throw new Error('IfcOpenShell window product oracle failed: ' + run.status);
