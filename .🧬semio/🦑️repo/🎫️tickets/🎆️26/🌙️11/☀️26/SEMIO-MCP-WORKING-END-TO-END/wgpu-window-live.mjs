import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js'
import { readFileSync } from 'node:fs'
import { setTimeout as delay } from 'node:timers/promises'
import assert from 'node:assert/strict'

const fixture = JSON.parse(readFileSync(new URL('./wgpu-window-fixture.json', import.meta.url)))
const { SEMIO_WGPU_MCP_URL: endpoint, SEMIO_WGPU_MCP_TOKEN: token } = process.env
assert.ok(endpoint && token, 'Set SEMIO_WGPU_MCP_URL and SEMIO_WGPU_MCP_TOKEN')
const client = new Client({ name: 'wgpu-window-regression', version: '1' })
const transport = new StreamableHTTPClientTransport(new URL(endpoint), { requestInit: { headers: { Authorization: `Bearer ${token}` } } })
const read = async uri => {
  const result = await client.readResource({ uri })
  assert.equal(result.contents.length, 1)
  return JSON.parse(result.contents[0].text)
}
const focus = async windowId => client.callTool({ name: fixture.focusTool, arguments: windowId === null ? {} : { windowId } })
const eventually = async check => {
  const deadline = Date.now() + fixture.timeoutMs
  let failure
  do {
    try { return await check() } catch (error) { failure = error; await delay(100) }
  } while (Date.now() < deadline)
  throw failure
}
const verify = (value, windowId, instanceId, active) => {
  assert.equal(value.windowId, windowId)
  assert.equal(value.activeWindowId, active)
  assert.equal(value.selectionStatus, 'available')
  assert.equal(value.untrusted?.schema, fixture.untrustedSchema)
  assert.equal(value.untrusted?.content?.instanceId, instanceId)
  assert.equal(String(value.untrusted?.content?.capture?.identity?.appInstanceId), instanceId)
  assert.ok(value.untrusted?.content?.capture?.state?.selection != null)
}
let initial
try {
  await client.connect(transport)
  const topology = await read('semio://window')
  initial = topology.activeWindowId
  assert.ok(initial === null || typeof initial === 'string', 'Shell must report its actual focus')
  assert.ok(Array.isArray(topology.windows), 'Shell must report committed windows')
  const eligible = []
  const failures = []
  for (const window of topology.windows) {
    const id = window.windowId
    if (typeof id !== 'string' || !/^[A-Za-z0-9._~-]+$/.test(id) || id === fixture.missingWindow || eligible.some(row => row.window === id)) continue
    try {
      const capture = await read(fixture.windowSelectionPrefix + id)
      const instance = capture.untrusted?.content?.instanceId
      assert.equal(typeof instance, 'string')
      verify(capture, id, instance, initial)
      eligible.push({ window: id, instance })
    } catch (error) { failures.push({ window: id, error: String(error) }) }
  }
  assert.ok(eligible.length >= 2, `Two live selectable windows are required: ${JSON.stringify({ eligible, failures })}`)
  assert.ok(!topology.windows.some(window => window.windowId === fixture.missingWindow), 'Fixture missing-window ID exists in this shell')
  const [{ window: a, instance: ia }, { window: b, instance: ib }] = eligible
  const first = await focus(a)
  assert.notEqual(first.isError, true, JSON.stringify(first))
  await eventually(async () => verify(await read(fixture.selectionUri), a, ia, a))
  verify(await read(fixture.windowSelectionPrefix + b), b, ib, a)
  const missing = await focus(fixture.missingWindow)
  assert.equal(missing.isError, true, JSON.stringify(missing))
  verify(await read(fixture.selectionUri), a, ia, a)
  const second = await focus(b)
  assert.notEqual(second.isError, true, JSON.stringify(second))
  await eventually(async () => verify(await read(fixture.selectionUri), b, ib, b))
  verify(await read(fixture.windowSelectionPrefix + a), a, ia, b)
  console.log('Mounted WGPU focus, missing-window refusal and exact instance selection reads passed')
} finally {
  try {
    if (initial !== undefined) {
      const restored = await focus(initial)
      assert.notEqual(restored.isError, true, 'Failed to restore original focus')
      await eventually(async () => assert.equal((await read('semio://window')).activeWindowId, initial))
    }
  } finally { await client.close() }
}
