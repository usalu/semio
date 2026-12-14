import { execFileSync } from 'node:child_process';
const file = new URL('./verify-wall-sweep-run-frame.py', import.meta.url);
const python = process.env.PYTHON || '.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python';
execFileSync(python, ['-B', decodeURIComponent(file.pathname)], { stdio: 'inherit' });
