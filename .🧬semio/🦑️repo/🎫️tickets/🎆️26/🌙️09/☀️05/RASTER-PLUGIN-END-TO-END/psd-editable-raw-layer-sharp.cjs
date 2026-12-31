const fs = require('node:fs');
const path = require('node:path');
const sharp = require('sharp');
const fixture = path.join(process.cwd(), '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/editable-raw-layers.txt');
(async () => {
  const rows = fs.readFileSync(fixture, 'utf8').trim().split('\n');
  for (const row of rows) {
    const fields = row.split('|'); const [top,left,bottom,right] = fields[1].split(',').map(Number);
    const width=right-left, height=bottom-top, pixels=Buffer.from(fields[6], 'hex');
    const png=await sharp(pixels,{raw:{width,height,channels:4}}).png().toBuffer();
    const decoded=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    if(decoded.info.width!==width||decoded.info.height!==height||!decoded.data.equals(pixels)) throw Error('RGBA mismatch: '+fields[0]);
    if(fields[7]) { const [mt,ml,mb,mr]=fields[7].split(',').map(Number), mask=Buffer.from(fields[8],'hex'); const pngMask=await sharp(mask,{raw:{width:mr-ml,height:mb-mt,channels:1}}).png().toBuffer(); const out=await sharp(pngMask).greyscale().raw().toBuffer({resolveWithObject:true}); if(out.info.width!==mr-ml||out.info.height!==mb-mt||!out.data.equals(mask)) throw Error('mask mismatch: '+fields[0]); }
  }
  process.stdout.write(rows.length+' signed layer geometries and raw planes matched sharp PNG round trips\n');
})().catch(error=>{console.error(error);process.exitCode=1});
