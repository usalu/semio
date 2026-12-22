// SEMIO_WGPU_MCP_URL and SEMIO_WGPU_MCP_TOKEN: the running gateway a WGPU shell is attached to
import assert from 'node:assert/strict'
import { join } from 'node:path'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js'
import { runCapabilities } from './ui-live-common.mjs'

const { SEMIO_WGPU_MCP_URL: endpoint, SEMIO_WGPU_MCP_TOKEN: token } = process.env
assert.ok(endpoint && token, 'Set SEMIO_WGPU_MCP_URL and SEMIO_WGPU_MCP_TOKEN')
const client = new Client({ name: 'ui-live-wgpu', version: '1' })
await client.connect(new StreamableHTTPClientTransport(new URL(endpoint), { requestInit: { headers: { Authorization: `Bearer ${token}` } } }))
try {
  await runCapabilities(client, 'wgpu', join(import.meta.dirname, '🗑️generated', 'C'))
} finally {
  await client.close()
}
