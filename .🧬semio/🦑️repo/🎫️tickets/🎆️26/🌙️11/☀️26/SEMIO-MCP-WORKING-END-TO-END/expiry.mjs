import {execFileSync} from 'node:child_process'
import {globSync,readFileSync} from 'node:fs'
import Ajv from 'ajv/dist/2020.js'
import assert from 'node:assert/strict'
const policy=JSON.parse(readFileSync('.mcp.json')).mcpServers.semio.args.at(-1)
const binary=process.env.SEMIO_OS_MCP_BIN || globSync('.cache/b/r/m/published/*/prototype/semio-os-mcp')[0]
const input=['server/discover','tools/list'].map((method,id)=>JSON.stringify({jsonrpc:'2.0',id,method,params:{}})).join('\n')+'\n'
const wire=execFileSync(binary,['stdio','--operation-policy',policy,'--host-driver-policy',policy.replace('💡️host-operation','🏛️host-driver')],{input,encoding:'utf8'})
const output=JSON.parse(wire.trim().split('\n').at(-1)).result.tools.find(t=>t.name==='action_prepare').outputSchema
const expiry=output.anyOf.find(b=>b.properties?.expiresAtMs).properties.expiresAtMs
console.log(expiry)
const validate=new Ajv().compile(expiry)
for(const v of [-1,0,0.5,1000])assert.equal(validate(v),Number.isInteger(v)&&v>=0)
