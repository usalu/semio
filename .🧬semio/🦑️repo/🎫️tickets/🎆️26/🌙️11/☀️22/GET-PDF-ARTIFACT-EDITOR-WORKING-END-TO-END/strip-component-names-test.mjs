import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
const dir = path.dirname(fileURLToPath(import.meta.url));
const scratch = path.join(dir, '🗑️generated', 'strip-test');
fs.mkdirSync(scratch, { recursive: true });
for (const test of JSON.parse(fs.readFileSync(path.join(dir, 'strip-component-names-cases.json')))) {
  const input = path.join(scratch, 'in.wasm'), output = path.join(scratch, 'out.wasm');
  fs.writeFileSync(input, Buffer.from(test.input, 'hex'));
  const run = spawnSync(process.execPath, [path.join(dir, 'strip-component-names.mjs'), input, output], { encoding: 'utf8' });
  if (run.status !== 0 || fs.readFileSync(output).toString('hex') !== test.output) throw new Error(test.name + ': ' + run.stderr);
  console.log('passed ' + test.name);
}
fs.rmSync(scratch, { recursive: true, force: true });
