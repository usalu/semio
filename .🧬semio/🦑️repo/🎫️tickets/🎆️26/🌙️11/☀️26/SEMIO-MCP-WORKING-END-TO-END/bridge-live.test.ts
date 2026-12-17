import {test,expect} from 'vitest'
import {renderHook,waitFor,act} from '@testing-library/react'
import {mkdtempSync,readFileSync,readdirSync,writeFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {planAgentOpenDialogV1} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️agent-dialog-open/🟦️.ts'
import {useAgentBridge} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🟦️.tsx'

test('React shell bridge exchanges commands and human messages with semio stdio',async()=>{
 const ticket=resolve(import.meta.dirname)
 const dir=mkdtempSync(join(ticket,'🗑️generated','bridge-'))
 const flow=join(dir,'flow.jsonl')
 const rows=readFileSync(join(ticket,'🧪️flow-ui-shell.jsonl'),'utf8').trim().split('\n').map(line=>JSON.parse(line))
 writeFileSync(flow,rows.map(row=>JSON.stringify(row.attempts?{...row,attempts:60,interval:0.1}:row)).join('\n'))
 const checkout=resolve(ticket,'../../../../../../..')
 const env={...process.env,S_AGENT_BRIDGE_DIR:dir,PROBE_FOLDER:dir,PROBE_STDERR:join(dir,'gateway.stderr')}
 const binary=process.env.SEMIO_CENSUS_NATIVE_BINARY
 if(binary){
  const config=JSON.parse(readFileSync(join(checkout,'.mcp.json'),'utf8')).mcpServers.semio
  const catalog=resolve(checkout,config.args[config.args.indexOf('--catalog')+1])
  Object.assign(env,{NATIVE_BINARY:binary,NATIVE_ENV:join(dir,'native-env.json')})
  writeFileSync(join(dir,'native-env.json'),JSON.stringify({SEMIO_PLUGIN_CATALOG:catalog}))
 }
 const child=spawn('python3',[join(ticket,'🐍️probe-flow.py'),flow,'40'],{cwd:checkout,env})
 const done=once(child,'exit')
 let output=''
 child.stdout.on('data',data=>output+=data)
 child.stderr.on('data',data=>console.error(data.toString()))
 const offers=join(dir,'offers')
 try{
  await waitFor(()=>expect(readdirSync(offers)).toHaveLength(1),{timeout:10000})
  const config=JSON.parse(readFileSync(join(offers,readdirSync(offers)[0]),'utf8'))
  const hook=renderHook(()=>useAgentBridge({config,admitShellCommand(command){
   if(command.type!=='openDialog') return null
   const plan=planAgentOpenDialogV1({app:{dialogs:[{id:'createArtifact'}]}},command)
   return plan.ok?null:plan.fault
  }}))
  try{
   await waitFor(()=>expect(hook.result.current.status,hook.result.current.lastError??'connecting').toBe('open'),{timeout:8000})
   act(()=>{expect(hook.result.current.sendAgentMessage('ui-flow-human')).toBe(true)})
   await done
   expect(JSON.parse(output.trim().split('\n').at(-1)!).summary).toMatchObject({failed:[],skipped:[],calls:rows.length})
   expect(JSON.stringify(hook.result.current.conversation)).toContain('ui-shell flow')
  }finally{hook.unmount()}
 }finally{
  if(child.exitCode===null) child.kill()
  writeFileSync(join(ticket,'🗑️generated','bridge-live.jsonl'),output)
 }
},60000)
