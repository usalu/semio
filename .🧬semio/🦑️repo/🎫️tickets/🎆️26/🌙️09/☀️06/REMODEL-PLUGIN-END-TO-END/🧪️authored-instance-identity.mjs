import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
const ticket = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(ticket, '../../../../../../..');
const root = path.join(repo, '✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any');
const component = path.join(root, '📚️examples/🧱️components');
const require = createRequire(path.join(repo, 'package.json'));
const Ajv = require('ajv');
const { NodeIO } = require('@gltf-transform/core');
const json = async p => JSON.parse(await fs.readFile(p, 'utf8'));
const source = await json(path.join(component, '🏠️two-dwellings.json'));
const schema = await json(path.join(component, '🧬️assembly.schema.json'));
const fixture = await json(path.join(root, '🧬️schema/🧩️component-assembly/🧪️tests/🔣️.json'));
const validate = new Ajv({ strict: false }).compile(schema);
if (!validate(source)) throw Error(JSON.stringify(validate.errors));
const ids = source.instances.map(x => x.id);
if (new Set(ids).size !== ids.length || ids.some(id => typeof id !== 'string' || !id)) throw Error('placement identities must be unique and nonempty');
const glb = await new NodeIO().read(path.join(component, '🏠️two-dwellings-source.glb'));
const nodes = glb.getRoot().listNodes().filter(node => node.getMesh());
if (nodes.length !== ids.length || fixture.instances.length !== ids.length) throw Error('placement count');
const meshRefs = new Map();
for (const node of nodes) {
  const mesh = node.getMesh(), name = mesh.getName();
  if (meshRefs.has(name) && meshRefs.get(name) !== mesh) throw Error('geometry is not shared: '+name);
  meshRefs.set(name, mesh);
}
if (meshRefs.size !== 4) throw Error('component count');
const number=x=>{const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt('0x'+x.bits));return b.readDoubleBE()};
const near = (a,b) => a.length === b.length && a.every((v,i) => Math.abs(v-b[i]) < 1e-6);
for (const item of source.instances) {
  const expected = fixture.instances.find(x => x.id === item.id);
  const node = nodes.find(x => x.getName() === item.id);
  const rotation = item.quarterTurn ? [0,0,Math.SQRT1_2,Math.SQRT1_2] : [0,0,0,1];
  if (!expected || !node || expected.componentId !== item.component || node.getMesh().getName() !== item.component || !near(expected.translation.map(number),item.translation) || !near(node.getTranslation(),item.translation) || !near([...expected.rotationWxyz.slice(1).map(number),number(expected.rotationWxyz[0])],rotation) || !near(node.getRotation(),rotation) || !near(expected.scale.map(number),[1,1,1]) || !near(node.getScale(),[1,1,1])) throw Error('placement differs: '+item.id);
}
console.log('13 named placements match the authored source and bundled shared meshes');
