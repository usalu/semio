const fs = require('fs');
const Decimal = require('decimal.js');
const path = require('path');
const cp = require('child_process');
const root = path.resolve('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any');
const generated = path.join(__dirname, '🗑️generated');
const exe = path.join(generated, process.platform === 'win32' ? 'en1997-review.exe' : 'en1997-review');
fs.mkdirSync(generated, { recursive: true });
const build = cp.spawnSync('rustc', [path.join(__dirname, 'en1997-eccentricity-driver.rs'), '-o', exe], { encoding: 'utf8', env: { ...process.env, EN1997_REVIEW_SOURCE: path.join(root, '🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🏛️foundations/eccentricity.rs') } });
if (build.status !== 0) throw Error(build.stderr || String(build.error));
try {
  for (const row of JSON.parse(fs.readFileSync(path.join(root, '🧪️tests/🧫️fixtures/📇️catalogue/eccentricity.json'), 'utf8'))) {
    for (const [e, d, expected] of [['eb', 'b', 'b_trigger'], ['el', 'l', 'l_trigger']]) {
      const triggered = new Decimal(row[e]).abs().mul(3).gt(row[d]);
      if (triggered !== row[expected]) throw Error(JSON.stringify(row));
      for (const [reference, assessment, conclusion, verdict] of [['', '', '', 'Unverified'], ['note', '', 'adequate', 'Unverified'], ['note', 'review', '', 'Unverified'], ['note', 'review', 'adequate', 'Adequate'], ['note', 'review', 'inadequate', 'Inadequate']]) {
        const run = cp.spawnSync(exe, [String(row[e]), String(row[d]), reference, assessment, conclusion], { encoding: 'utf8' });
        if (run.status !== 0 || run.stdout.trim() !== (triggered ? verdict : 'NotRequired')) throw Error(run.stderr || run.stdout);
      }
    }
  }
  console.log('Forty production reviews agree with decimal.js and evidence cases.');
} finally {
  fs.unlinkSync(exe);
}
