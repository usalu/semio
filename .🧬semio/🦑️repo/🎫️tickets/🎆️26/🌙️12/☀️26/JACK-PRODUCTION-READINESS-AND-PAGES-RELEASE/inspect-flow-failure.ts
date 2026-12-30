import { readdir, readFile, stat } from 'node:fs/promises';
const root = process.cwd();
const log = await readFile(`${root}/.cache/f/runs/20261228T043745221Z-15099-ey1qd5/output.log`, 'utf8');
const lines = log.split('\n');
console.log('log lines', lines.length);
console.log(lines.filter(x => !x.includes('[capacity]') && /error|fail|wasm|cargo|panic|stale|exit|artifact|script|provider/i.test(x)).slice(-45).map(x => x.slice(0, 600)).join('\n'));
const dir = `${root}/.cache/b/p/m/browser/release/flow`;
try { for (const n of await readdir(dir)) { const s = await stat(`${dir}/${n}`); console.log('artifact', n, s.size, s.mtime.toISOString()); } } catch (e) { console.log('artifact directory', String(e)); }
const needle = '🧰️framework/🔨️modules/🖱️ui/🧱️elements/📍️PointPlot/📦️packages/🦀️rust';
for (const n of ['bun.lock', 'bun.lockb', 'package.json']) { try { const f = await readFile(`${root}/${n}`,'utf8'); console.log(n, 'contains PointPlot Rust', f.includes(needle), 'bytes',f.length); } catch {} }
try { console.log('former path', (await stat(`${root}/${needle}`)).isDirectory()); } catch(e) { console.log('former path', String(e)); }
try { console.log('former path entries', await readdir(`${root}/${needle}`)); } catch {}
try { const s = await stat(`${root}/bun.lock`); console.log('lock mtime', s.mtime.toISOString()); } catch {}
