//! 🧪️ The TypeScript stroke model reaches the same neutral paint and preserves geometry.
import {describe,it,expect} from 'vitest';
import fixture from '../🧫️fixtures/🔣️.json';
import baseline from '../../../../../🧬️schema/✅️validation/🧪️.json';
import {editStrokePaint,strokeFill,type PaintedStroke} from '../../../../../🧬️schema/🎨️fill/🖌️stroke-paint/🟦️.ts';
import {placeGradient,type FillEdit} from '../../../../../🧬️schema/🎨️fill/🟦️.ts';

describe('stroke paint neutral command cases',()=>{
 for(const row of fixture.cases){
  if(row.error && row.error!=='drawing.fill.stroke-needs-paint')continue;
  it(row.name,()=>{
   const before=structuredClone((baseline.base.layers[0] as any).children[0].attributes.stroke) as PaintedStroke;
   const edit=row.edit as unknown as FillEdit;
   if(row.error){expect(()=>editStrokePaint(before,edit)).toThrow(row.error);return;}
   const previous=strokeFill(before);const after=editStrokePaint(before,edit);
   if(edit.kind==='type'&&after.paint&&after.paint.kind!==previous.kind)after.paint=placeGradient(previous,after.paint,fixture.bounds as [number,number,number,number]);
   expect(after).toEqual({...before,paint:row.paint});
  });
 }
});
