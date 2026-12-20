import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StreamableHTTPClientTransport} from '@modelcontextprotocol/sdk/client/streamableHttp.js'
import {randomBytes} from 'node:crypto'
import {createServer} from 'node:net'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
import {readFileSync,mkdtempSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {setTimeout as delay} from 'node:timers/promises'
import assert from 'node:assert/strict'
const g=join(import.meta.dirname,'🗑️generated')
const socket=createServer()
socket.listen(0,'127.0.0.1')
await once(socket,'listening')
const {port}=socket.address()
socket.close()
const folder=mkdtempSync(join(g,'http-'))
const {args}=JSON.parse(readFileSync('.mcp.json')).mcpServers.semio
const operation=args[args.indexOf('--operation-policy')+1]
const catalog=resolve(args[args.indexOf('--catalog')+1])
const binary=process.env.SEMIO_OS_MCP_BIN??join(g,'target/debug/semio-os-mcp')
const bimCancellation=process.argv.includes('--bim-cancel')
const modelPath=bimCancellation?process.env.SEMIO_SDK_BIM_MODEL:process.env.SEMIO_SDK_NOTE_MODEL
assert.ok(!bimCancellation||modelPath,'SEMIO_SDK_BIM_MODEL is required for the cancellation probe')
const modelEnvironment=modelPath&&JSON.parse(readFileSync(modelPath,'utf8'))
const scopes=bimCancellation?'workspace.read,artifact.write,ui.observe':modelEnvironment?'workspace.read,artifact.write':'workspace.read'
const child=spawn(binary,['http','--folder',folder,'--audit-dir',join(folder,'audit'),'--scopes',scopes,'--port',String(port),'--operation-policy',operation,'--host-driver-policy',operation.replace('💡️host-operation','🏛️host-driver')],{env:{PATH:process.env.PATH,HOME:process.env.HOME,SystemRoot:process.env.SystemRoot,S_LOCAL_CREDENTIAL_FD:'3',SEMIO_PLUGIN_CATALOG:catalog,SEMIO_DIRECT_CHILD_BENIGN:'preserved',...(process.env.RUST_MIN_STACK?{RUST_MIN_STACK:process.env.RUST_MIN_STACK}:{}),...modelEnvironment},stdio:['ignore','ignore','inherit','pipe']})
const capability='session.v1.'+randomBytes(16).toString('hex')+'.'+randomBytes(32).toString('hex')
const hubOrigin='http://127.0.0.1:'+port
const frame=Buffer.from(JSON.stringify({schema:'semio.local.consumer-credential/v1',clientClass:'mcp',hubOrigin,capability,expiresAtMs:Date.now()+120000}))
const length=Buffer.alloc(4)
length.writeUInt32BE(frame.length)
child.stdio[3].end(Buffer.concat([length,frame]))
const client=new Client({name:'local-sdk',version:'1.0'})
const url=new URL('/mcp',hubOrigin)

async function cancelBimPrepare(){
 const artifactId='http-bim-cancel'
 const created=await client.callTool({name:'artifact_create',arguments:{artifactId,kind:'s.bim.model'}},undefined,{timeout:120_000})
 assert.equal(created.structuredContent?.pluginId,'bim',JSON.stringify(created))
 const headers={Authorization:'Bearer '+capability,'Content-Type':'application/json'}
 const post=(body,timeout)=>fetch(url,{method:'POST',headers,body:JSON.stringify({jsonrpc:'2.0',...body}),signal:AbortSignal.timeout(timeout)})
 const requestId='bim-prepare'
 const token='bim-prepare-progress'
 const capabilityId='bim.s.bim.model@1/*#editor.cmd.analyseModel'
 const prepare=post({
  id:requestId,method:'tools/call',
  params:{name:'action_prepare',arguments:{capabilityId,target:{artifactRef:artifactId,pluginId:'bim',appId:'s.bim.model@1/*#editor'},input:{},context:{locale:'en',terminology:'native'}},_meta:{progressToken:token}}
 },240_000).then(async response=>({status:response.status,body:await response.json()}))
 let earlyReply
 prepare.then(reply=>{earlyReply=reply}, error=>{earlyReply={error:String(error)}})
 const deadline=Date.now()+60_000
 let started=false
 const observed=new Set()
 while(Date.now()<deadline&&!started&&!earlyReply){
  const events=await fetch(url,{headers,signal:AbortSignal.timeout(10_000)})
  assert.equal(events.status,200)
  const messages=(await events.text()).split('\n').filter(line=>line.startsWith('data: ')).map(line=>JSON.parse(line.slice(6)))
  for(const row of messages){
   if(row.method==='notifications/progress'&&row.params?.progressToken===token)observed.add(row.params.message)
  }
  started=observed.has('loading-document')
  if(!started&&!earlyReply)await delay(200)
 }
 assert.ok(started,JSON.stringify({expectedPhase:'loading-document',observed:[...observed],earlyReply}))
 const cancelled=await post({method:'notifications/cancelled',params:{requestId,reason:'integration test'}},10_000)
 assert.equal(cancelled.status,202)
 const {status,body}=await prepare
 assert.equal(status,200)
 assert.equal(body.id,requestId)
 assert.equal(body.result?.structuredContent?.code,'CANCELLED',JSON.stringify(body))
 console.log('Authenticated HTTP cancelled active BIM document preparation from a second request')
}

try{
 let response
 for(let i=0;i<300&&child.exitCode===null;i++){
  try{response=await fetch(url,{method:'POST',body:'{}'});break}catch{await delay(100)}
 }
 assert.equal(response?.status,401)
 console.log('Anonymous request refused')
 await client.connect(new StreamableHTTPClientTransport(url,{requestInit:{headers:{Authorization:'Bearer '+capability}}}))
 const tools=await client.listTools()
 for(const name of ['context_resolve','capabilities_search','capabilities_describe'])
  assert.ok(tools.tools.some(tool=>tool.name===name),name)
 const answer=await client.callTool({name:'context_resolve',arguments:{locale:'de'}})
 assert.ok(!answer.isError)
 const discovery=await client.callTool({name:'capabilities_search',arguments:{query:'context.resolve',limit:1}})
 assert.ok(!discovery.isError)
 assert.equal(discovery.structuredContent.results.length,1)
 const id=discovery.structuredContent.results[0].capabilityId
 assert.equal(id,'context.resolve')
 const definition=await client.callTool({name:'capabilities_describe',arguments:{capabilityId:id}})
 assert.ok(!definition.isError)
 assert.equal(definition.structuredContent.id,id)
 console.log('SDK HTTP discovery, catalog reading and German context passed')
 if(bimCancellation)await cancelBimPrepare()
 else if(modelEnvironment){
  const artifactId='http-note'
  const created=await client.callTool({name:'artifact_create',arguments:{artifactId,kind:'note.document'}})
  assert.ok(!created.isError,JSON.stringify(created))
  assert.equal(created.structuredContent.pluginId,'note')
  const snapshot=await client.callTool({name:'artifact_snapshot',arguments:{artifactId}})
  assert.ok(!snapshot.isError,JSON.stringify(snapshot))
  const {schema,content}=snapshot.structuredContent.untrusted
  assert.equal(schema,'semio.mcp.untrusted-content/v1')
  assert.ok(content.packBase64.length&&content.sprBase64.length)
  console.log('Authenticated HTTP created a native Note artifact and read its snapshot')
 }
}finally{
 await client.close()
 if(child.exitCode===null)child.kill()
}
