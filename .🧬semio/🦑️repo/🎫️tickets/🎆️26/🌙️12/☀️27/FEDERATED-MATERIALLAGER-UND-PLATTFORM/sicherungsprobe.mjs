import assert from 'node:assert/strict'
import {backup,DatabaseSync} from 'node:sqlite'
import {mkdir,mkdtemp,readdir} from 'node:fs/promises'
import {homedir} from 'node:os'
import {join,resolve} from 'node:path'

const source=join(homedir(),'.mit-bestand','studio')
const output=resolve(process.argv[2])
await mkdir(output,{recursive:true})
const target=await mkdtemp(join(output,'sicherung-'))
const names=(await readdir(source)).filter(name=>name.endsWith('.sqlite'))
assert(names.includes('studio-4380.sqlite')&&names.filter(name=>name.startsWith('stock-')).length===3)
for(const name of names){
 const current=new DatabaseSync(join(source,name),{readOnly:true})
 try{await backup(current,join(target,name))}finally{current.close()}
 const restored=new DatabaseSync(join(target,name),{readOnly:true})
 try{
  assert.equal(restored.prepare('PRAGMA integrity_check').get().integrity_check,'ok')
  const {count}=restored.prepare('SELECT count(*) AS count FROM events').get()
  assert(count>0)
  console.log(name,count)
 }finally{restored.close()}
}
console.log('SQLite snapshots verified',target)
