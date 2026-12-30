import {spawn} from 'node:child_process'
import {access,readFile,realpath} from 'node:fs/promises'
import {constants,createReadStream} from 'node:fs'
import {createHash} from 'node:crypto'
import {isAbsolute,relative,sep} from 'node:path'
import {setTimeout as delay} from 'node:timers/promises'

const [capture,workspace,packageDir,generated,pidText]=process.argv.slice(2)
const pid=Number(pidText)
if(![capture,workspace,packageDir,generated].every(path=>path&&isAbsolute(path))||!Number.isSafeInteger(pid)||pid<=1)throw Error('arguments')
const active=()=>{
 try{process.kill(pid,0);return true}catch(error){if(error.code==='ESRCH')return false;throw error}
}
async function report(){
 const raw=await readFile(capture,'utf8').catch(error=>{if(error.code!=='ENOENT')throw error})
 if(raw)try{return JSON.parse(raw)}catch(error){if(!active())throw error}
}
const run=(file,args=[],environment={})=>new Promise((done,fail)=>{
 const child=spawn('repo',['tools','exec','--light','node','--',file,...args],{stdio:'inherit',env:{...process.env,...environment}})
 child.on('error',fail)
 child.on('close',(code,signal)=>code===0?done():fail(Error(file+' · '+(signal||code))))
})
console.log('Warten auf den Abschluss des nativen Builds',pid)
let receipt=await report()
while(!receipt&&active()){
 await delay(5000)
 receipt=await report()
}
receipt??=await report()
if(receipt?.exit?.status!==0)throw Error('Nativer Build · '+(receipt?.exit?.status??'ohne Bericht'))
const bytes=await readFile(receipt.receipt.path)
if(createHash('sha256').update(bytes).digest('hex')!==receipt.receipt.sha256)throw Error('Build-Beleg passt nicht zum Abschlussnachweis')
const build=JSON.parse(bytes)
const unit=build.units.findLast(({message})=>message?.target?.name==='mit-bestand-engine'&&message.executable)
const artifact=unit?.artifacts.find(a=>build.strings[a.path]===unit.message.executable)
if(build.status!==0||!artifact)throw Error('Engine fehlt im Build-Beleg')
const executable=await realpath(unit.message.executable)
const location=relative(await realpath(workspace),executable)
if(!location||location.startsWith('..'+sep)||location==='..'||isAbsolute(location))throw Error('Engine außerhalb des Build-Volumes')
await access(executable,constants.X_OK)
const digest=createHash('sha256')
for await(const chunk of createReadStream(executable))digest.update(chunk)
if(digest.digest('hex')!==artifact.sha256)throw Error('Engine passt nicht zum Build-Beleg')
await run('♻️mit-bestand/betrieb/build.mjs',[packageDir],{MB_ENGINE:executable})
await run('♻️mit-bestand/tests/wfc-konflikte.mjs',[packageDir])
await run('♻️mit-bestand/tests/wfc-rezept.mjs',[packageDir])
await run('♻️mit-bestand/tests/mengenabgleich.mjs',[packageDir])
await run('♻️mit-bestand/tests/kollektionen.mjs',[generated,packageDir])
await run('♻️mit-bestand/tests/dispatch.mjs',[generated,packageDir])
await run('♻️mit-bestand/tests/dateitransfer.mjs',[generated,'--package='+packageDir])
await run('♻️mit-bestand/tests/demo-zugang.mjs',[generated,'--package='+packageDir])
await run('♻️mit-bestand/tests/sicherung.mjs',[generated,'--package='+packageDir])
await run('♻️mit-bestand/tests/typologien-detailliert.mjs',['--package='+packageDir])
await run('♻️mit-bestand/tests/typologien-entwurf.mjs',['--package='+packageDir])
await run('♻️mit-bestand/tests/browser.mjs',['--package='+packageDir])
console.log('WFC-Paket abgenommen',packageDir)
