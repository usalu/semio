import assert from 'node:assert/strict'
import {execFileSync,spawn} from 'node:child_process'
import {access} from 'node:fs/promises'
import {setTimeout as delay} from 'node:timers/promises'

const [pidText,previous,next,mode]=process.argv.slice(2)
const pid=Number(pidText)
assert(Number.isSafeInteger(pid)&&pid>1)
await Promise.all([access(previous),access(next)])
assert(execFileSync('ps',['-p',pidText,'-o','command='],{encoding:'utf8'}).trim().endsWith(' '+previous))
const gone=async()=>{
 for(let i=0;i<60;i++){
  try{process.kill(pid,0)}catch(error){if(error.code==='ESRCH')return true;throw error}
  await delay(100)
 }
 return false
}
let child
for(const signal of ['SIGINT','SIGTERM'])process.on(signal,()=>child?.kill(signal))
process.kill(pid,'SIGTERM')
assert(await gone(),'Previous demo still uses the listening ports')
const run=file=>spawn(process.execPath,[file],{stdio:'inherit'})
function stopped(process){
 if(process.exitCode!==null||process.signalCode!==null)return Promise.resolve(process.exitCode)
 return new Promise((ok,fail)=>{process.once('exit',ok);process.once('error',fail)})
}
async function ready(process){
 for(let i=0;i<40;i++){
  if(process.exitCode!==null||process.signalCode!==null)return false
  try{
   const roles=await Promise.all([4380,4381,4382,4383].map(async port=>{
    const url='http://127.0.0.1:'+port
    const response=await fetch(url+'/api/info',{signal:AbortSignal.timeout(300)})
    const info=await response.json()
    if(mode==='--ops'&&!(await fetch(url+'/health/ready',{signal:AbortSignal.timeout(300)})).ok)return false
    return response.ok&&info.contract.dispatch&&info.role
   }))
   if(roles.join(',')==='studio,stock,stock,stock')return true
  }catch{}
  await delay(250)
 }
 return false
}
child=run(next)
if(!await ready(child)){
 console.error('New release did not become ready. Restarting previous demo.')
 const wait=stopped(child)
 child.kill()
 await wait
 child=run(previous)
}
process.exitCode=(await stopped(child))||0
