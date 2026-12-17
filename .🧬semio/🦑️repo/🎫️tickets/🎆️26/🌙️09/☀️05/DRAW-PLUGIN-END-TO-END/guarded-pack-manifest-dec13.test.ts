import {test,expect} from 'bun:test';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {posix,win32} from 'node:path';
import Ajv from 'ajv';
import {validateJsonSchemaSubset} from '../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts';

const schema=JSON.parse(readFileSync(fileURLToPath(new URL('../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json',import.meta.url)),'utf8'));
test('normalized candidate is an official Land Stage and preserves portable relative paths',()=>{
 const validator=new Ajv({strict:false}).compile({...schema,$ref:'#/definitions/Stage'});
 for(const [label,entries,changed] of [['guarded-draw',179,164],['guarded-draw-dock',183,168],['guarded-draw-projection',184,169]]){
 const manifest=JSON.parse(readFileSync(fileURLToPath(new URL('./🗑️generated/'+label+'-official-manifest-dec13.json',import.meta.url)),'utf8'));
 const mapping=JSON.parse(readFileSync(fileURLToPath(new URL('./🗑️generated/'+label+'-normalized-mapping-dec13.json',import.meta.url)),'utf8'));
 expect(validator(manifest)).toBe(true);
 expect(validateJsonSchemaSubset({...schema,$ref:'#/definitions/Stage'},manifest)).toEqual([]);
 expect(Object.keys(manifest.bases).length).toBe(entries);
 expect(mapping.rows.filter(row=>row.changed).length).toBe(changed);
 for(const row of mapping.rows){
  expect(posix.isAbsolute(row.path)).toBe(false);expect(win32.isAbsolute(row.path)).toBe(false);
  expect(posix.normalize(row.path)).toBe(row.path);
  expect(win32.normalize(row.path).replaceAll('\\','/')).toBe(row.path);
  expect(row.path.length).toBeLessThanOrEqual(256);
  expect(manifest.bases[row.path]).toBe(row.base);
 }
 }
});
