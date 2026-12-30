import {test,expect} from 'bun:test';
import Ajv from 'ajv/dist/2020';
import {resolve} from 'node:path';
import {makeFixture} from './ifc-earlier-private-label-fixture.ts';
import cases from './ifc-earlier-logical-cases.json';
import schema from './ifc-earlier-logical.schema.json';
if (process.env.IFC_EARLIER_LOGICAL_OVERLAY === '1') (await import('./ifc-earlier-logical-overlay.ts')).register();
const base=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards');
const specs={IFC4:{dir:'4️⃣4/🪆️subsets/✳️any',file:'name-owner.ts',cls:'Ifc4NameOwner'},IFC2X3:{dir:'🔖️2x3/🪆️subsets/🧱️base',file:'🪟️details/name-owner.ts',cls:'Ifc2x3NameOwner'}} as const;
test('neutral logical vectors',()=>{const valid=new Ajv({strict:true}).compile(schema);expect(valid(cases)).toBe(true);expect(valid([{before:'U',after:'X'}])).toBe(false);});
test('draft replay retains only validated logical values',async()=>{const path=resolve(base,'🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts'),{readEditionDraftCommands}=await import(path),command={kind:'setPrivateScalar',product:30n,set:2n,relation:3n,property:1n,value:{kind:'logical',value:'U'}};const result=readEditionDraftCommands([command]);expect(result).toEqual([command]);expect(result[0].value).not.toBe(command.value);expect(()=>readEditionDraftCommands([{...command,value:{kind:'logical',value:'X'}}])).toThrow();});
for (const edition of ['IFC4','IFC2X3'] as const) test(edition+' validates a private logical at proof and atomic history boundaries',async()=>{
 const p=resolve(base,specs[edition].dir),io=await import(resolve(p,'🚪️io/🟦️.ts')),module=await import(resolve(p,'🚪️io',specs[edition].file));
 for(const row of cases){const source=(await makeFixture(edition)).replace("IFCLABEL('Reference A')",`IFCLOGICAL(.${row.before}.)`),snapshot=edition==='IFC4'?io.decodeIfc4(source):io.decodeIfc2x3(source),owner=new module[specs[edition].cls](snapshot),address={product:edition==='IFC4'?30n:17n,set:9002n,relation:9003n,property:9001n},control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}},revision=owner.revision;
 const proof=await owner.checkPrivateScalar(revision,address,'q','IFCLOGICAL',()=>{});expect(proof.value).toEqual({kind:'logical',value:row.before});
 const changed=await owner.setPrivateScalar(revision,{...address,value:{kind:'logical',value:row.after}},control);expect(changed.value).toEqual({kind:'logical',value:row.after});
 await expect(owner.setPrivateScalar(revision,{...address,value:{kind:'logical',value:row.after}},control)).rejects.toThrow();
 expect((await owner.undoControlled(owner.revision,control)).value).toEqual({kind:'logical',value:row.before});expect((await owner.redoControlled(owner.revision,control)).value).toEqual({kind:'logical',value:row.after});
 }
},30000);
for (const edition of ['IFC4','IFC2X3'] as const) test(edition+' cancellation leaves logical snapshot and history intact',async()=>{const p=resolve(base,specs[edition].dir),io=await import(resolve(p,'🚪️io/🟦️.ts')),module=await import(resolve(p,'🚪️io',specs[edition].file));let source=(await makeFixture(edition)).replace("IFCLABEL('Reference A')",'IFCLOGICAL(.U.)'),at=source.lastIndexOf('ENDSEC;');source=source.slice(0,at)+Array.from({length:300},(_,i)=>`#${20000+i}=IFCPROPERTYSINGLEVALUE('f',$,IFCINTEGER(1),$);\n`).join('')+source.slice(at);const snapshot=edition==='IFC4'?io.decodeIfc4(source):io.decodeIfc2x3(source),owner=new module[specs[edition].cls](snapshot),address={product:edition==='IFC4'?30n:17n,set:9002n,relation:9003n,property:9001n},before=owner.snapshot(),revision=owner.revision,abort=new AbortController(),control={signal:abort.signal,yieldControl:async()=>{},progress:(phase:string)=>{if(phase==='edition-label-copy')abort.abort();}};await expect(owner.setPrivateScalar(revision,{...address,value:{kind:'logical',value:'T'}},control)).rejects.toThrow();expect(owner.snapshot()).toEqual(before);expect(owner.revision).toBe(revision);expect(owner.canUndo).toBe(false);},30000);
