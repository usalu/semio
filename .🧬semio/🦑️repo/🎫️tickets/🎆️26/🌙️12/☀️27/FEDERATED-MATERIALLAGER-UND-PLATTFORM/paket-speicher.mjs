import {createHash,randomUUID} from 'node:crypto'
import {existsSync,linkSync,lstatSync,readFileSync,readdirSync,renameSync,rmSync,statfsSync} from 'node:fs'
import {homedir} from 'node:os'
import {join} from 'node:path'

const root=join(homedir(),'.mit-bestand','releases')
const apply=process.argv.includes('--apply')
const volumeSpace=()=>{
 const fs=statfsSync(root,{bigint:true})
 return Number(fs.bavail*fs.bsize)
}
const before=volumeSpace()
const inventory=new Map()
let duplicateBytes=0,duplicates=0
for(const directory of readdirSync(root,{withFileTypes:true})){
 // 🎁 Standalone release directories contain immutable build outputs only.
 const parent=join(root,directory.name)
 if(!directory.isDirectory()||!/^2026-12-(27|28|29)-[a-z0-9-]+$/.test(directory.name)||!existsSync(join(parent,'server.mjs'))||!existsSync(join(parent,'ui','ui.json')))continue
 for(const name of readdirSync(parent,{recursive:true})){
  const file=join(parent,name),stat=lstatSync(file)
  if(!stat.isFile()||stat.size<4096||!(/^(ui|engine|geometry)[/\\]/.test(name)))continue
  const bytes=readFileSync(file)
  const key=[name,stat.dev,stat.mode,stat.uid,stat.gid,bytes.length,createHash('sha256').update(bytes).digest('hex')].join(':')
  const first=inventory.get(key)
  if(!first){inventory.set(key,{file,inode:stat.ino});continue}
  if(first.inode===stat.ino||!bytes.equals(readFileSync(first.file)))continue
  duplicateBytes+=stat.blocks*512
  duplicates++
  if(!apply)continue
  const temporary=join(parent,'.link-'+randomUUID())
  try{
   linkSync(first.file,temporary)
   const current=lstatSync(file)
   if(current.ino!==stat.ino||current.mtimeMs!==stat.mtimeMs)throw Error('Release file changed')
   renameSync(temporary,file)
  }finally{rmSync(temporary,{force:true})}
 }
}
console.log({apply,duplicates,duplicateMiB:Math.round(duplicateBytes/1048576),freeGiB:(volumeSpace()/1073741824).toFixed(2),releasedMiB:Math.round((volumeSpace()-before)/1048576)})
