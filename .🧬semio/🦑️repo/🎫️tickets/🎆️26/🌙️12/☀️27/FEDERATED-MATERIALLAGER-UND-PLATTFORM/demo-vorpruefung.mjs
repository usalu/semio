import assert from 'node:assert/strict'
import {writeFile} from 'node:fs/promises'
import {join,resolve} from 'node:path'

const output=resolve(process.argv[2])
const base='http://127.0.0.1:4380'
const info=await fetch(base+'/api/info').then(response=>response.json())
const token=info.accounts?.['Mira Engel']
assert(token&&info.contract.assessment)
const headers={Authorization:'Bearer '+token}
const state=await fetch(base+'/api/state',{headers}).then(response=>response.json())
const design=state.designs.find(d=>d.key==='sample01'&&d.result)
assert(design)
const route=info.contract.assessment.endpoint.replace('{design}',design.key).replace('{revision}',design.revision)
const response=await fetch(base+route,{headers})
assert.equal(response.status,200)
const source=await response.text(),report=JSON.parse(source)
assert.equal(report.design.key,design.key)
assert.equal(report.design.revision,design.revision)
assert.deepEqual(report.result,design.result)
assert.equal(report.inputs.weather.length,8760)
await writeFile(join(output,'vorpruefung-markthalle.json'),source)
console.log('Markthalle · Export stimmt mit der gespeicherten Vorprüfung überein')
