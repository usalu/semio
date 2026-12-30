const { spawnSync } = require('node:child_process');
const path = require('node:path');
const ticket = __dirname;
const source = path.join(ticket, 'unicode-word-16', 'word_break.rs');
const binary = path.join(ticket, '🗑️generated', 'word-break-test');
for (const [command, args] of [
  ['rustup', ['run', 'nightly-2026-07-20', 'rustc', '--edition=2021', '--test', source, '-o', binary]],
  [binary, []],
]) {
  const result = spawnSync(command, args, { stdio: 'inherit' });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}
