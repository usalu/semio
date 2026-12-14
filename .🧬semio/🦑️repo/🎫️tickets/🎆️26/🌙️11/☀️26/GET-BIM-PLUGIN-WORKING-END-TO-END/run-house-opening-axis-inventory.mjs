import { execFileSync } from 'node:child_process';
try {
  const output = execFileSync('.cache/b/d/m/python/environments/workspace-3b97251b6599d245/bin/python', ['.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/verify-house-opening-axis-inventory.py'], { encoding: 'utf8' });
  process.stdout.write(output);
} catch (error) {
  if (error.stdout) process.stdout.write(error.stdout);
  if (error.stderr) process.stderr.write(error.stderr);
  process.exit(error.status ?? 1);
}
