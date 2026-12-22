import {ResourceUpdatedNotificationSchema,ToolListChangedNotificationSchema} from '@modelcontextprotocol/sdk/types.js'
import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {readFileSync, mkdtempSync, globSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
import {createInterface} from 'node:readline'
import {setTimeout as delay} from 'node:timers/promises'
import assert from 'node:assert/strict'
import {collectSdkSurface, verifySdkSurface} from './sdk-current-surface.mjs'
const generated = join(import.meta.dirname,'🗑️generated')
const folder = mkdtempSync(join(generated,'sdk-'))
const config = JSON.parse(readFileSync('.mcp.json')).mcpServers.semio
const fixture = JSON.parse(readFileSync(globSync('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔄️end-to-end/🧫️fixtures/*.json')[0]))
const modelEnvironment = process.env.SEMIO_SDK_NOTE_MODEL && JSON.parse(readFileSync(process.env.SEMIO_SDK_NOTE_MODEL,'utf8'))
const binary = process.env.SEMIO_OS_MCP_BIN || globSync('.cache/b/r/m/published/*/prototype/semio-os-mcp')[0]
const configured = process.argv.includes('--configured')
const release = process.argv.includes('--release')
const surface = process.argv.includes('--surface')
const inventoryOnly = process.argv.includes('--inventory-only')
const noteHistory = process.argv.includes('--note-history')
const noteExport = process.argv.includes('--note-export')
const note = Boolean(modelEnvironment) || process.argv.includes('--note')
function noteTimeoutMs(name, fallback, minimum) {
 const raw=process.env[name]
 if(raw===undefined) return fallback
 assert.ok(/^[0-9]+$/.test(raw),`${name} must be an integer in milliseconds`)
 const value=Number(raw)
 assert.ok(Number.isSafeInteger(value) && value>=minimum && value<=2_147_483_647,`${name} is out of range`)
 return value
}
const noteRpcTimeout = noteTimeoutMs('SEMIO_SDK_NOTE_RPC_TIMEOUT_MS',240000,1)
const noteModelRetry = noteTimeoutMs('SEMIO_SDK_NOTE_MODEL_RETRY_MS',120000,0)
const startupTimeout = Number(process.env.SEMIO_SDK_LAUNCHER_TIMEOUT_MS || 0)
const expectedDigest = process.env.SEMIO_SDK_EXPECTED_DIGEST
const previousDigest = process.env.SEMIO_SDK_PREVIOUS_DIGEST
const waitForPublication = expectedDigest || previousDigest
assert(Number.isSafeInteger(startupTimeout) && startupTimeout >= 0 && startupTimeout <= 2_147_483_647)
assert(!release || configured, '--release requires --configured')
assert(!noteExport || configured && process.argv.includes('--note') && !inventoryOnly, '--note-export requires --configured and --note without --inventory-only')
assert(!noteHistory || configured && note && !inventoryOnly, '--note-history requires --configured and --note')
assert(!(expectedDigest && previousDigest), 'Choose one publication digest check')
assert(!waitForPublication || configured && !process.env.SEMIO_OS_MCP_BIN && /^[a-f0-9]{64}$/.test(waitForPublication), 'A publication digest requires the configured gateway without a binary override')
const ref = {artifactId:note?'sdk-note':fixture.artifactId}
const seed = note?{kind:'note.document'}:{kind:fixture.kind,initial:fixture.initial}
const rpcOptions = note?{timeout:noteRpcTimeout}:undefined

function verifySnapshot(snapshot) {
 const {content,provenance}=snapshot.untrusted
 const pack=Buffer.from(content.packBase64,'base64')
 const spr=Buffer.from(content.sprBase64,'base64')
 assert.equal(provenance.revision.contentSha256,createHash('sha256').update(pack).update(spr).digest('hex'))
 return content
}

function verifyNoteExport(exported) {
 assert.equal(exported.artifactId,ref.artifactId)
 assert.equal(exported.pluginId,'note')
 assert.ok(typeof exported.format === 'string' && exported.format.length > 0)
 assert.ok(typeof exported.jobHandle === 'string' && exported.jobHandle.length > 0)
 const {content,provenance}=exported.untrusted
 assert.equal(typeof content.contentBase64,'string')
 const bytes=Buffer.from(content.contentBase64,'base64')
 assert.ok(bytes.length > 0)
 assert.equal(bytes.toString('base64'),content.contentBase64)
 assert.equal(exported.contentBytes,bytes.length)
 assert.equal(provenance.revision.contentSha256,createHash('sha256').update(bytes).digest('hex'))
}

async function readHistory(client) {
 const result = await client.readResource({uri:`semio://artifact/${ref.artifactId}/history`},rpcOptions)
 const editIds = JSON.parse(result.contents[0].text).appliedEditIds
 assert.ok(Array.isArray(editIds))
 return editIds
}

async function verifyNoteHistory(client,call) {
 const before = await readHistory(client)
 const prepared = await call('action_prepare',{
  capabilityId:'note.s.note.note@1/*#editor.cmd.setGridVisible',
  target:{artifactRef:ref.artifactId,pluginId:'note',appId:'s.note.note@1/*#editor'},
  input:{}
 })
 console.log('Prepared the Note setGridVisible action')
 const applied = await call('action_invoke',{preparedActionHandle:prepared.preparedHandle,expectedRevision:prepared.expectedRevision})
 const after = await readHistory(client)
 const edits = applied.postconditions.filter(condition=>condition.startsWith('edit:'))
 assert.equal(edits.length,1)
 const editId = edits[0].slice('edit:'.length)
 assert.ok(editId && !before.includes(editId))
 assert.equal(after.filter(id=>id===editId).length,1)
 assert.deepEqual(after.filter(id=>id!==editId),before)
 assert.ok(applied.undoToken)
 console.log('Applied the Note action and verified edit ID',editId)
 await call('history_undo',{undoToken:applied.undoToken})
 assert.deepEqual(await readHistory(client),before)
 console.log('Undid the Note edit and verified the original history')
 await call('history_redo',{undoToken:applied.undoToken})
 assert.deepEqual(await readHistory(client),after)
 console.log('Redid the Note edit and verified the applied history')
 return after
}

async function checkSurface(client) {
 const rows = readFileSync(join(import.meta.dirname,'🧪️flow-surface.jsonl'),'utf8').trim().split('\n').map(line=>JSON.parse(line))
 const resourceRows = rows.filter(row=>row.method==='resources/read')
 for (const {params,expect} of resourceRows) {
  const uri = params.uri.replace('surface-note-${run}',ref.artifactId).replaceAll('${run}','sdk')
  if (expect==='ok') {
   const result = await client.readResource({uri})
   assert.ok(result.contents.length,uri)
   assert.ok(result.contents.every(content=>content.uri===uri),uri)
  } else {
   await assert.rejects(client.readResource({uri}),error=>error.data?.gatewayCode===expect,uri)
  }
 }
 const promptNames = rows.filter(row=>row.method==='prompts/get').map(row=>row.params.name)
 const {prompts} = await client.listPrompts()
 assert.deepEqual(prompts.map(prompt=>prompt.name).sort(),[...promptNames].sort())
 for (const name of promptNames) {
  const english = await client.getPrompt({name,arguments:{locale:'en'}})
  const german = await client.getPrompt({name,arguments:{locale:'de'}})
  assert.ok(english.messages.length && german.messages.length,name)
  assert.notDeepEqual(english.messages,german.messages,name)
 }
 console.log(`Read ${resourceRows.length} resource cases and ${promptNames.length} prompts in English and German`)
}

let original
let editedHistory
let firstNativePid
for(const write of inventoryOnly ? [false] : [true,false]){
 const client = new Client({name:'semio-verification',version:'1.0.0'})
 const ready=Promise.withResolvers()
 client.setNotificationHandler(ToolListChangedNotificationSchema,async()=>ready.resolve())
 const writeScopes = noteHistory ? config.args[config.args.indexOf('--scopes')+1] : 'workspace.read,artifact.write'
 const args = ['--folder',folder,'--scopes',write?writeScopes:'workspace.read']
 const env = {...config.env,...modelEnvironment,S_AGENT_BRIDGE_DIR:join(folder,'bridge')}
 for(const name of ['SEMIO_LANGUAGE','SEMIO_FLEET_GRAPH']){
  if(process.env[name]!==undefined && env[name]===undefined) env[name]=process.env[name]
 }
 if (release) env.SEMIO_BUILD_MODE='release'
 if (process.env.SEMIO_OS_MCP_BIN) env.SEMIO_OS_MCP_BIN=binary
 if (configured && process.env.SEMIO_SDK_LAUNCHER_MACHINE_STATE) env.SEMIO_MACHINE_STATE_DIRECTORY=process.env.SEMIO_SDK_LAUNCHER_MACHINE_STATE
 if (surface && !configured) env.SEMIO_PLUGIN_CATALOG = join(process.cwd(),config.args[config.args.indexOf('--catalog')+1])
 const operation = config.args[config.args.indexOf('--operation-policy')+1]
 const transport = new StdioClientTransport(configured ? {
  command:config.command, env,
  ...(waitForPublication ? {stderr:'pipe'} : {}),
  args:[...config.args.slice(0,config.args.indexOf('--folder')),...args,...config.args.slice(config.args.indexOf('--operation-policy'))]
 } : {
  command:binary, env,
  args:['stdio',...args,'--operation-policy',operation,'--host-driver-policy',operation.replace('💡️host-operation','🏛️host-driver')]
 })
 const publication=Promise.withResolvers()
 const diagnostics=waitForPublication ? createInterface({input:transport.stderr}) : undefined
 diagnostics?.on('line',line=>{
  console.error(line)
  const prefix='[semio-os-mcp] serving-publication '
  if(!line.startsWith(prefix))return
  let receipt
  try{receipt=JSON.parse(line.slice(prefix.length))}catch{return}
  if(typeof receipt?.digest!=='string'||!/^[a-f0-9]{64}$/.test(receipt.digest)||!Number.isSafeInteger(receipt.nativePid)||receipt.nativePid<=0)return
  if(expectedDigest ? receipt.digest===expectedDigest : receipt.digest!==previousDigest)publication.resolve(receipt)
 })
 try{
  await client.connect(transport,startupTimeout ? {timeout:startupTimeout} : undefined)
  if(waitForPublication){
   const timeout=setTimeout(()=>publication.reject(new Error('The required serving publication did not start')),startupTimeout || 120000)
   try{
    const receipt = await publication.promise
    if(write) firstNativePid = receipt.nativePid
    else if(!inventoryOnly) assert.notEqual(receipt.nativePid,firstNativePid)
    console.log('Verified serving publication',receipt)
   }finally{clearTimeout(timeout)}
  }
  console.log(client.getServerVersion())
  let {tools}=await client.listTools()
  if(!tools.length&&client.getServerVersion()?.version==='warming'){
   const timeout=setTimeout(()=>ready.reject(new Error('tool publication notification deadline')),startupTimeout || 120000)
   try{await ready.promise}finally{clearTimeout(timeout)}
   console.log('Tool publication notified')
   tools=(await client.listTools()).tools
  }
  console.log(tools.length,(await client.listResources()).resources.length,(await client.listPrompts()).prompts.length)
  const toolNames = tools.map(tool => tool.name).sort()
  assert.equal(toolNames.length,29)
  assert.equal(new Set(toolNames).size,29)
  console.log(JSON.stringify({tools:toolNames}))
  if(inventoryOnly) continue
  const call=async(name,args=ref)=>{
   const retryUntil=note && name==='artifact_create' ? Date.now()+noteModelRetry : 0
   let answer
   while(true){
    answer=await client.callTool({name,arguments:args},undefined,rpcOptions)
    if(!answer.isError || Date.now()>=retryUntil) break
    const error=answer.structuredContent
    if(error?.retryable!==true || error.details?.cause!=='model-missing') break
    await delay(Math.min(5000,Math.max(0,retryUntil-Date.now())))
    if(Date.now()>=retryUntil) break
   }
   assert.ok(!answer.isError,JSON.stringify(answer))
   console.log(name)
   return answer.structuredContent
  }
  if(write){
   const rosterUri = 'semio://workspace/artifacts'
   const updated = Promise.withResolvers()
   if(surface){
    verifySdkSurface(await collectSdkSurface(client, rpcOptions))
    client.setNotificationHandler(ResourceUpdatedNotificationSchema,async ({params})=>{
     if(params.uri===rosterUri) updated.resolve()
    })
    await client.subscribeResource({uri:rosterUri})
   }
   const created = await call('artifact_create',{...ref,...seed})
   if(note) assert.equal(created.pluginId,'note')
   if(surface){
    const timeout=setTimeout(()=>updated.reject(new Error('workspace resource notification deadline')),5000)
    try{await updated.promise}finally{clearTimeout(timeout)}
    await client.unsubscribeResource({uri:rosterUri})
    console.log('Workspace resource update received and subscription removed')
   }
   await call('artifact_open')
   assert.equal((await call('artifact_validate')).valid,true)
   if(noteExport) {
    const exported=await call('artifact_export')
    verifyNoteExport(exported)
    const job=await call('job_get',{jobHandle:exported.jobHandle})
    assert.equal(job.kind,'artifact.export')
    assert.equal(job.status,'SUCCEEDED')
    assert.equal(job.result?.artifactId,ref.artifactId)
    assert.equal(job.result?.jobHandle,exported.jobHandle)
    console.log('Verified Note export bytes and session-owned job')
   }
   if(noteHistory) editedHistory=await verifyNoteHistory(client,call)
   else await readHistory(client)
   original=verifySnapshot(await call('artifact_snapshot'))
   assert.ok(original)
   if(surface) await checkSurface(client)
  }else{
   if(noteHistory) await call('artifact_open')
   assert.deepEqual(verifySnapshot(await call('artifact_snapshot')),original)
   if(noteHistory) assert.deepEqual(await readHistory(client),editedHistory)
   console.log('Persisted content matches after restart')
  }
 }finally{try{await client.close()}finally{diagnostics?.close()}}
}
