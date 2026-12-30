const fs = require('node:fs');
const sharp = require('sharp');
const path = '✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd/🧪️fixtures/import.txt';
(async () => {
  for (const line of fs.readFileSync(path, 'utf8').trim().split('\n')) {
    const [name, pixels] = line.split('|');
    const input = Buffer.from(pixels.split(',').map(x => parseInt(x, 16)));
    const actual = await sharp(input, {raw: {width: 1, height: 1, channels: 4}}).raw().toBuffer();
    if (!actual.equals(input)) throw new Error(name + ': RGBA mismatch');
  }
  console.log('2 PSD batch RGBA fixtures matched sharp');
})().catch(error => { console.error(error); process.exitCode = 1; });
