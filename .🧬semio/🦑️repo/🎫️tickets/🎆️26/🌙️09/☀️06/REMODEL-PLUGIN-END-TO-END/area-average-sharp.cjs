const fs=require('node:fs');
const path=require('node:path');
const sharp=require('sharp');
const fixture=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
const dir=process.argv[3];
(async()=>{for(const [i,row] of fixture.cases.entries()){const raw=fs.readFileSync(path.join(dir,'case-'+i+'.raw'));const png=await sharp(raw,{raw:{width:row.targetWidth,height:row.targetHeight,channels:4}}).png().toBuffer();const actual=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});if(actual.info.width!==row.targetWidth||actual.info.height!==row.targetHeight||!actual.data.equals(raw))throw Error('sharp pixel mismatch '+i);console.log(i+' sharp PNG round-trip '+actual.info.width+'x'+actual.info.height)}})().catch(error=>{console.error(error);process.exitCode=1});
