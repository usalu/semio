const fs = require('node:fs');
const sharp = require('sharp');
const fixture = JSON.parse(fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🖋️svg-picture/fixtures.json', 'utf8'));
(async () => {
  for (const row of fixture.cases.filter(row => row.accepted)) {
    const { data, info } = await sharp(Buffer.from(row.svg)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    if (info.width !== row.width || info.height !== row.height) throw new Error(row.id + ': dimensions');
    if (row.id === 'rectangle' && !data.subarray(0, 4).equals(Buffer.from([255,0,0,255]))) throw new Error(row.id + ': pixel');
    for (const sample of row.samples ?? []) {
      const offset = (sample.y * info.width + sample.x) * 4;
      if (!data.subarray(offset, offset + 4).equals(Buffer.from(sample.rgba))) throw new Error(row.id + ': gradient pixel');
    }
  }
  console.log(`${fixture.cases.filter(row => row.accepted).length} admitted SVG fixtures matched sharp dimensions and paint samples`);
})().catch(error => { console.error(error); process.exitCode = 1; });
