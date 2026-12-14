import { execFileSync } from 'node:child_process';
const target = new URL('./verify-straight-window-prefix.py', import.meta.url);
const python = '.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python';
execFileSync(python, ['-B', decodeURIComponent(target.pathname)], { stdio: 'inherit' });
