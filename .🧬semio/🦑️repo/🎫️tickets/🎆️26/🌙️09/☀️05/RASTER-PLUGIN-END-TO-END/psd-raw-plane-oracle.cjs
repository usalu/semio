const fs = require('node:fs');
const sharp = require('sharp');

async function main() {
  const fixture = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
  const source = Buffer.from(fixture.rgba);
  for (let channel = 0; channel < 4; channel++) {
    const actual = await sharp(source, { raw: { width: fixture.width, height: fixture.height, channels: 4 } })
      .extractChannel(channel).raw().toBuffer();
    if (!actual.equals(Buffer.from(fixture.planes[channel]))) throw new Error(`channel ${channel} differs`);
  }
  console.log('Sharp independently matched all four planar byte vectors');
}
main().catch(error => { console.error(error); process.exitCode = 1; });
