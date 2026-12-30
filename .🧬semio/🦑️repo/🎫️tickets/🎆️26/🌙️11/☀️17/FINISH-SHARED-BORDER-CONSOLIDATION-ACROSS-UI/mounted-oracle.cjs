const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')
const Ajv = require('ajv')
const {BoxGeometry, Box3, Vector3} = require('three')
const read = file => fs.readFileSync(file, 'utf8')
const json = file => JSON.parse(read(file))
const defs = "🧰️framework/🔨️modules/🛂️manifest/🔡️mutation-inputs/🦀️.rs"
const ajv = new Ajv({strict:false,validateFormats:false})
const docs = [...read(defs).matchAll(/const INPUT_\w+_SCHEMA_JSON: &str = include_str!\("([^"]+)"\)/g)].map(([,file])=>json(path.resolve(path.dirname(defs),file)))
assert.equal(docs.length,10)
ajv.addSchema(docs)
for (const doc of docs) assert(ajv.getSchema(doc.$id))
for (const name of ["✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/snapshot","✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/import", "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔌️mounted/export"]) {
 const test = ajv.compile(json(name+'.schema.json'))
 assert(test(json(name+'.json')),JSON.stringify(test.errors))
}
const cases = Object.fromEntries(json("🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations/🧪️tests/🧫️fixtures/operations.json").cases.map(c=>[c.name,c]))
const box = new BoxGeometry()
const vertices = Array.from({length:24},(_,i)=>new Vector3().fromBufferAttribute(box.attributes.position,i))
const centers = Array.from({length:6},(_,i)=>new Box3().setFromPoints(vertices.slice(4*i,4*i+4)).getCenter(new Vector3()))
const bounds = new Box3().setFromPoints(centers)
for (const k of ['min','max']) assert.deepEqual(bounds[k].toArray(),cases['subdivide-smooth-box'].expected[k])
const edge = cases['delete-edge'].edges[0].map(v=>new Vector3(...v))
const remaining = new Set(), edges = new Set()
let faces = 0
for(let i=0;i<24;i+=4) {
 const quad = vertices.slice(i,i+4)
 if(edge.every(v=>quad.some(u=>u.equals(v)))) continue
 faces++
 for(const v of quad) {
  remaining.add(v.toArray().join())
  for(const u of quad) if(u.distanceTo(v)===1) edges.add([u.toArray().join(),v.toArray().join()].sort().join('|'))
 }
}
assert.equal(remaining.size-edges.size+faces,cases['delete-edge'].expected.euler)
assert(edge[0].distanceTo(edge[1]) < 2*cases['bevel-too-wide'].params.amount)
console.log('10 schema documents, mounted snapshot/import/export, smooth face bounds, Euler characteristic and bevel limit passed')
