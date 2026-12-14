import { existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
const workspacePython = resolve('.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python');
const python = process.env.PYTHON || (existsSync(workspacePython) ? workspacePython : 'python3');
const run = spawnSync(python, [resolve(import.meta.dir, 'verify-curved-window-fill.py')], {stdio: 'inherit'});
if (run.status !== 0) throw new Error('IfcOpenShell curved window fill oracle failed: ' + run.status);
