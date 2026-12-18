import assert from 'node:assert/strict'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js'

const { SEMIO_WGPU_MCP_URL: endpoint, SEMIO_WGPU_MCP_TOKEN: token } = process.env
assert.ok(endpoint && token, 'Set SEMIO_WGPU_MCP_URL and SEMIO_WGPU_MCP_TOKEN to the authenticated mounted gateway')
const client = new Client({ name: 'mounted-action-registry', version: '1' })
const transport = new StreamableHTTPClientTransport(new URL(endpoint), { requestInit: { headers: { Authorization: `Bearer ${token}` } } })
try {
  await client.connect(transport)
  const tools = []
  let cursor
  do {
    const page = await client.listTools(cursor ? { cursor } : {})
    tools.push(...page.tools)
    cursor = page.nextCursor
  } while (cursor)
  const names = tools.map(tool => tool.name)
  assert.ok(names.includes('action_prepare') && names.includes('action_invoke'), 'Gateway does not expose the expected agent action protocol')
  const candidates = names.filter(name => /^(action|ui)_|intent|window/i.test(name)).sort()
  const known = new Set(['action_prepare', 'action_invoke', 'action_cancel', 'ui_focus', 'ui_reveal', 'ui_dialog_open'])
  assert.deepEqual(candidates.filter(name => !known.has(name)), [], `A new potential mounted action tool needs inspection: ${JSON.stringify(candidates)}`)
  console.log(JSON.stringify({ result: 'no separate mounted action or intent tool advertised', candidates, limitation: 'Registry inspection only; no action was executed and no selection mutation was verified.' }))
} finally {
  await client.close()
}
