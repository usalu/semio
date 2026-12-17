import {ResourceUpdatedNotificationSchema,ToolListChangedNotificationSchema} from '@modelcontextprotocol/sdk/types.js'
import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {readFileSync, mkdtempSync, globSync} from 'node:fs'
import {join} from 'node:path'
import assert from 'node:assert/strict'
const generated = join(import.meta.dirname,'🗑️generated')
const folder = mkdtempSync(join(generated,'sdk-'))
const config = JSON.parse(readFileSync('.mcp.json')).mcpServers.semio
const fixture = JSON.parse(readFileSync(globSync('🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔄️end-to-end/🧫️fixtures/*.json')[0]))
const modelEnvironment = process.env.SEMIO_SDK_NOTE_MODEL && JSON.parse(readFileSync(process.env.SEMIO_SDK_NOTE_MODEL,'utf8'))
const binary = process.env.SEMIO_OS_MCP_BIN || globSync('.cache/b/r/m/published/*/prototype/semio-os-mcp')[0]
const configured = process.argv.includes('--configured')
const surface = process.argv.includes('--surface')
const inventoryOnly = process.argv.includes('--inventory-only')
const note = Boolean(modelEnvironment) || process.argv.includes('--note')
const startupTimeout = Number(process.env.SEMIO_SDK_LAUNCHER_TIMEOUT_MS || 0)
assert(Number.isSafeInteger(startupTimeout) && startupTimeout >= 0 && startupTimeout <= 2_147_483_647)
const ref = {artifactId:note?'sdk-note':fixture.artifactId}
const seed = note?{kind:'s.note.note@1/*#editor'}:{kind:fixture.kind,initial:fixture.initial}
const rpcOptions = note?{timeout:240000}:undefined

async function checkSurface(client) {
 const rows = readFileSync(join(import.meta.dirname,'🧪️flow-surface.jsonl'),'utf8').trim().split('\n').map(line=>JSON.parse(line))
 const resourceRows = rows.filter(row=>row.method==='resources/read')
 const {resourceTemplates} = await client.listResourceTemplates()
 assert.deepEqual(resourceTemplates.map(template=>template.uriTemplate).sort(),[
  'semio://artifact/{artifactId}',
  'semio://artifact/{artifactId}/inference/{field}',
  'semio://capability/{id}',
  'semio://job/{jobId}',
  'semio://ui/selection/{windowId}',
  'semio://window/{windowId}'
 ])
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
for(const write of inventoryOnly ? [false] : [true,false]){
 const client = new Client({name:'semio-verification',version:'1.0.0'})
 const ready=Promise.withResolvers()
 client.setNotificationHandler(ToolListChangedNotificationSchema,async()=>ready.resolve())
 const args = ['--folder',folder,'--scopes',write?'workspace.read,artifact.write':'workspace.read']
 const env = {...config.env,...modelEnvironment,S_AGENT_BRIDGE_DIR:join(folder,'bridge')}
 if (process.env.SEMIO_OS_MCP_BIN) env.SEMIO_OS_MCP_BIN=binary
 if (configured && process.env.SEMIO_SDK_LAUNCHER_MACHINE_STATE) env.SEMIO_MACHINE_STATE_DIRECTORY=process.env.SEMIO_SDK_LAUNCHER_MACHINE_STATE
 if (surface && !configured) env.SEMIO_PLUGIN_CATALOG = join(process.cwd(),config.args[config.args.indexOf('--catalog')+1])
 const operation = config.args[config.args.indexOf('--operation-policy')+1]
 const transport = new StdioClientTransport(configured ? {
  command:config.command, env,
  args:[...config.args.slice(0,config.args.indexOf('--folder')),...args,...config.args.slice(config.args.indexOf('--operation-policy'))]
 } : {
  command:binary, env,
  args:['stdio',...args,'--operation-policy',operation,'--host-driver-policy',operation.replace('💡️host-operation','🏛️host-driver')]
 })
 try{
  await client.connect(transport,startupTimeout ? {timeout:startupTimeout} : undefined)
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
   const answer=await client.callTool({name,arguments:args},undefined,rpcOptions)
   assert.ok(!answer.isError,JSON.stringify(answer))
   console.log(name)
   return answer.structuredContent
  }
  if(write){
   const rosterUri = 'semio://workspace/artifacts'
   const updated = Promise.withResolvers()
   if(surface){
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
   original=(await call('artifact_snapshot')).untrusted.content
   assert.ok(original)
   const history = await client.readResource({uri:'semio://artifact/'+ref.artifactId+'/history'},rpcOptions)
   assert.ok(Array.isArray(JSON.parse(history.contents[0].text).appliedEditIds))
   if(surface) await checkSurface(client)
  }else{
   assert.deepEqual((await call('artifact_snapshot')).untrusted.content,original)
   console.log('Persisted content matches after restart')
  }
 }finally{await client.close()}
}
