import { execFileSync } from 'node:child_process';
const file = new URL('./verify-house-opening-dispatch.py', import.meta.url);
const python = '.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python';
execFileSync(python, ['-B', decodeURIComponent(file.pathname)], { stdio: 'inherit' });
