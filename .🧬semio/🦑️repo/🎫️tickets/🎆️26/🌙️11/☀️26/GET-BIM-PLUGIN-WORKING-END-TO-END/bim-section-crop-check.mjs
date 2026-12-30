import fs from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';
import polygon from 'polygon-clipping';
const here=new URL('.',import.meta.url), read=f=>JSON.parse(fs.readFileSync(new URL(f,here)));
const rows=read('bim-section-crop-vectors.json'), validate=new Ajv2020().compile(read('bim-section-crop-vectors.schema.json'));
if(!validate(rows))throw Error(JSON.stringify(validate.errors));
const shape=([x0,y0,x1,y1])=>[[[[x0,y0],[x1,y0],[x1,y1],[x0,y1],[x0,y0]]]];
for(const r of rows){let actual=null;let [x0,y0,x1,y1]=r.rect;if(x1>x0&&y1>y0){const result=r.crop?polygon.intersection(shape(r.rect),shape(r.crop)):shape(r.rect);if(result.length){const points=result.flat(2);actual=[Math.min(...points.map(p=>p[0])),Math.min(...points.map(p=>p[1])),Math.max(...points.map(p=>p[0])),Math.max(...points.map(p=>p[1]))];}}if(JSON.stringify(actual)!==JSON.stringify(r.expected))throw Error(r.name+': '+JSON.stringify(actual));}
console.log('AJV schema and independent polygon intersection passed');
