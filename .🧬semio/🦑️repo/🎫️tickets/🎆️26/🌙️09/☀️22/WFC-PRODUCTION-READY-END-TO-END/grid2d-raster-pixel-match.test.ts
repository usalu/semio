/** 🧪️ Verify the packaged raster screenshot matcher against Sharp-composited synthetic pixels. */
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import sharp from 'sharp';
import {findRaster, type Fixture} from './grid2d-raster-pixel-match.ts';
const path='✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster.json';
const fixture=JSON.parse(await readFile(path,'utf8')) as Fixture;
const rgba=Buffer.from(fixture.rows.flatMap(row=>[...row].flatMap(index=>fixture.palette[Number(index)]!)));
const scaled=await sharp(rgba,{raw:{width:9,height:9,channels:4}}).resize(90,90,{kernel:'nearest'}).png().toBuffer();
const picture=await sharp({create:{width:130,height:130,channels:4,background:{r:30,g:58,b:138,alpha:1}}}).composite([{input:scaled,left:17,top:13}]).raw().toBuffer({resolveWithObject:true});
const backgrounds=[[30,58,138]] as const;
const found=findRaster(picture.data,picture.info.width,picture.info.height,fixture,backgrounds,3);
assert.ok(found && found.pitch===10,'The full Sharp-composited tile must match');
const opaque=structuredClone(fixture); opaque.palette[3]![3]=255;
assert.equal(findRaster(picture.data,picture.info.width,picture.info.height,opaque,backgrounds,3),null,'A renderer that discards alpha must fail');
const wrong=structuredClone(fixture); wrong.rows[4]='000000000';
assert.equal(findRaster(picture.data,picture.info.width,picture.info.height,wrong,backgrounds,3),null,'A missing row must fail');
console.log(JSON.stringify({passed:true,matched:found,negativeCases:['discarded-alpha','wrong-row']}));
