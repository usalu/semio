import {Client} from '@modelcontextprotocol/sdk/client/index.js'
import {StdioClientTransport} from '@modelcontextprotocol/sdk/client/stdio.js'
import {mkdtempSync,readFileSync} from 'node:fs'
import {join,resolve} from 'node:path'
import assert from 'node:assert/strict'
const folder=mkdtempSync(join(import.meta.dirname,'🗑️generated/catalog-'))
const args=JSON.parse(readFileSync('.mcp.json')).mcpServers.semio.args
const policy=args.at(-1)
const client=new Client({name:'catalog-check',version:'1'})
const transport=new StdioClientTransport({
 command:process.env.NATIVE_BINARY,
 args:['stdio','--folder',folder,'--no-bridge','--scopes',args[args.indexOf('--scopes')+1],'--operation-policy',policy,'--host-driver-policy',policy.replace('💡️host-operation','🏛️host-driver')],
 env:{...process.env,SEMIO_PLUGIN_CATALOG:resolve(args[args.indexOf('--catalog')+1])}
})
try {
 await client.connect(transport)
 const describe=capabilityId=>client.callTool({name:'capabilities_describe',arguments:{capabilityId}})
 for(const query of ['draw rectangle','add layer','export pdf','add a block to the note']){
  const call=()=>client.callTool({name:'capabilities_search',arguments:{query,limit:10}})
  const ids=result=>result.structuredContent.results.map(row=>row.capabilityId)
  const hits=ids(await call())
  assert.deepEqual(ids(await call()),hits)
  assert.equal(new Set(hits).size,hits.length)
  console.log(query,hits.slice(0,3))
  if(query==='draw rectangle'){
   assert.match(hits[0],/\.addLayer$/)
   assert.ok(hits.slice(0,5).filter(id=>id.startsWith('draw.io.')).length<=1)
   assert.ok(hits.slice(0,5).filter(id=>id.endsWith('.insert-rectangle')).length<=1)
  }
  if(query==='add layer')assert.match(hits[0],/\.addLayer$/)
  if(query==='export pdf')assert.match(hits[0],/\.exportPdf$/)
  if(query==='add a block to the note')assert.match(hits[0],/^note\..*\.addBlock$/)
 }
 for(const name of ['clearConditions','exportModel']){
  const {structuredContent:row}=await describe('bim.s.bim.model@1/*#editor.cmd.'+name)
  assert.equal(row.effects.destructive,true)
  assert.ok(['whenDestructive','always'].includes(row.policy.approval))
 }
 const gesture=await describe('bim.s.bim.model@1/*#editor.gestureLower')
 assert.equal(gesture.structuredContent.code,'NOT_FOUND')
 console.log('Catalog ranking and effective policies passed')
}finally{await client.close()}
