import {test,expect} from 'bun:test';
import {readFile} from 'node:fs/promises';
import {join} from 'node:path';
import Ajv from 'ajv';
const root='✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📌️worksheet-pin';
test('worksheet pin mutation has exact authored ownership and payload schema',async()=>{
 const owner=join(root,'🧬️mutations','📌️set-worksheet-pin');
 const descriptor=JSON.parse(await readFile(join(owner,'🔣️.json'),'utf8'));
 const schema=JSON.parse(await readFile(join(owner,'🧬️schema','🔣️.json'),'utf8'));
 expect(descriptor.owner).toBe(owner);expect(descriptor.semanticKind).toBe('set-worksheet-pin');expect(descriptor.aggregateVariant).toBe('SetWorksheetPin');
 expect(await readFile(join(owner,'🦀️.rs'),'utf8')).toContain('dsl::MutationLeaf');
 const aggregate=await readFile(join(root,'🧬️mutations','🦀️.rs'),'utf8');expect(aggregate).toContain('dsl::Mutations');expect(aggregate).toContain('SetWorksheetPin(SetWorksheetPin)');
 const validate=new Ajv().compile(schema);
 for(const row of [{relationshipId:'rId1'},{relationshipId:null},{}]) expect(validate(row)).toBe(true);
 for(const row of [{relationshipId:7},{other:'x'}]) expect(validate(row)).toBe(false);
});

test('mutation derive dependencies resolve to canonical owners',async()=>{
 const base=join(root,'📦️packages','🦀️rust');
 const manifest=Bun.TOML.parse(await readFile(join(base,'Cargo.toml'),'utf8')) as any;
 for(const name of ['semio-os-command','semio-framework-schema-state']){
  const dep=manifest.dependencies[name];expect(dep).toBeDefined();
  const owner=Bun.TOML.parse(await readFile(join(base,dep.path,'Cargo.toml'),'utf8')) as any;
  expect(owner.package.name).toBe(name);
 }
});
