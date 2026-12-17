import assert from 'node:assert/strict';
const f = await Bun.file('✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/through-profile-line.json').json();
const families = ['plasma','fiberLaser','oxyFuel','abrasiveWaterjet'];
const lines = f.cases.map(c => [families.indexOf(c.family ?? f.operation.family),
  ...['kerf','nozzleDiameter','standoff','maxStandoff','maxThickness','maxLength'].map(k => c[k] ?? f.operation[k]),
  ...(c.start ?? f.operation.start), ...(c.end ?? f.operation.end), c.angle ?? 0,
  Number(c.certified ?? true), Number(c.materialSupported ?? true), Number(c.edgeStart ?? true), Number(c.valid),
  ...(c.volumes ?? f.expected.volumes), ...(c.stock ?? f.stock).min, ...(c.stock ?? f.stock).max,
  c.travelLength ?? 0,
].join(' '));
const run = Bun.spawnSync([Bun.argv[2]], {stdin: Buffer.from(lines.join('\n'))});
assert.equal(run.exitCode, 0, run.stderr.toString());
console.log('Through-profile: '+lines.length+' native cases passed');
