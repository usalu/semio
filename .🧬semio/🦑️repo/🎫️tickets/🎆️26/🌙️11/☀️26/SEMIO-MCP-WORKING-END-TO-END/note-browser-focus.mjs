import assert from 'node:assert/strict'
import { readFileSync, readdirSync, realpathSync } from 'node:fs'
import { dirname, isAbsolute, join, relative, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js'

const ticket = dirname(fileURLToPath(import.meta.url))
const root = resolve(ticket, ...Array(7).fill('..'))
const generated = realpathSync(join(ticket, '🗑️generated'))
const required = name => { assert.ok(process.env[name], `Set ${name}`); return process.env[name] }
const ownDirectory = name => {
  const path = realpathSync(required(name))
  const remainder = relative(generated, path)
  assert.ok(remainder && !remainder.startsWith('..') && !isAbsolute(remainder), `${name} must be inside this ticket's generated directory`)
  return path
}
const origin = new URL(required('SEMIO_NOTE_BROWSER_URL'))
assert.ok(['http:', 'https:'].includes(origin.protocol) && ['127.0.0.1', 'localhost', '::1'].includes(origin.hostname), 'Use a local Note dev server')
const folder = ownDirectory('PROBE_FOLDER')
const bridge = ownDirectory('S_AGENT_BRIDGE_DIR')
assert.notEqual(folder, bridge)
assert.equal(readdirSync(folder).length, 0, 'PROBE_FOLDER must be empty')
assert.ok(readdirSync(bridge).every(entry => ['sessions', 'offers'].includes(entry)), 'Unexpected entries in isolated rendezvous')
const binary = realpathSync(required('NATIVE_BINARY'))
const suppliedEnv = JSON.parse(readFileSync(realpathSync(required('NATIVE_ENV')), 'utf8'))
const argv = JSON.parse(readFileSync(join(root, '.mcp.json'), 'utf8')).mcpServers.semio.args
const setting = flag => { const at = argv.indexOf(flag); assert.ok(at >= 0); return argv[at + 1] }
const policy = setting('--operation-policy')
const driver = join(dirname(policy), '🏛️host-driver-policy.json')
const shellUrl = new URL('/?plugin=note', origin)
const offerUrl = new URL('/__semio/agent-bridge', origin)
const offer = async () => {
  const response = await fetch(offerUrl)
  assert.ok(response.ok, 'The Note server did not expose its rendezvous endpoint')
  const value = await response.json()
  assert.equal(value.schema, 'semio.os.agent-bridge-offer/v1')
  if (value.offered === false) return null
  assert.equal(value.offered, true)
  assert.equal(Object.keys(value).length, 4)
  assert.ok(typeof value.admissionProof === 'string' && value.admissionProof.length > 0)
  const url = new URL(value.url)
  assert.ok(['ws:', 'wss:'].includes(url.protocol) && ['127.0.0.1','localhost','::1'].includes(url.hostname) && !url.username && !url.password && !url.hash)
  return value
}
const initialOffer = await offer()
assert.equal(initialOffer, null, 'The isolated server must not expose another gateway offer')
const env = { ...process.env, ...suppliedEnv, S_AGENT_BRIDGE_DIR: bridge }
const transport = new StdioClientTransport({ command: binary, args: ['stdio','--folder',folder,'--scopes',setting('--scopes'),'--operation-policy',policy,'--host-driver-policy',driver], cwd: root, env, stderr: 'ignore' })
const client = new Client({ name: 'note-browser-focus-regression', version: '1' })
const deadlineMs = 90000
const eventually = async predicate => {
  const end = Date.now() + deadlineMs
  let failure
  while (Date.now() < end) {
    try { const result = await predicate(); if (result) return result } catch (error) { failure = error }
    await delay(250)
  }
  throw failure ?? Error('Timed out waiting for real shell state')
}
const read = async uri => {
  const result = await client.readResource({ uri })
  assert.equal(result.contents.length, 1)
  return JSON.parse(result.contents[0].text)
}
const focus = async id => {
  const result = await client.callTool({ name:'ui_focus', arguments:id === null ? {} : { windowId:id } })
  assert.notEqual(result.isError, true, 'Shell refused the real focus request')
}
let browser, initial, changed = false
try {
  await client.connect(transport)
  await eventually(async () => (await offer()) !== null)
  browser = await chromium.launch({ headless:true, ...(process.env.SEMIO_NOTE_BROWSER_EXECUTABLE ? { executablePath:process.env.SEMIO_NOTE_BROWSER_EXECUTABLE } : {}) })
  const page = await (await browser.newContext({ viewport:{ width:1600,height:1000 }, locale:'en-US' })).newPage()
  await page.goto(shellUrl.href, { waitUntil:'domcontentloaded' })
  await eventually(async () => page.evaluate(() => document.documentElement.getAttribute('data-semio-os-ready') === 'note' && !document.documentElement.hasAttribute('data-semio-os-error')))
  await eventually(async () => page.locator('[data-semio-agent-presence-tone]').count())
  await eventually(async () => (await client.callTool({name:'context_resolve',arguments:{locale:'en'}})).structuredContent?.channel === 'shell')
  const topology = await read('semio://window')
  initial = topology.activeWindowId
  assert.ok(initial === null || typeof initial === 'string')
  const domIds = await page.locator('[data-window-id]').evaluateAll(nodes => [...new Set(nodes.map(node => node.getAttribute('data-window-id')).filter(Boolean))])
  const eligible = []
  for (const window of topology.windows) {
    if (!['note-composite','note-navigator'].includes(window.kind) || !domIds.includes(window.windowId) || !/^[A-Za-z0-9._~-]+$/.test(window.windowId)) continue
    const capture = await read(`semio://ui/selection/${window.windowId}`)
    if (capture.selectionStatus !== 'available') continue
    const inner = capture.untrusted?.content
    assert.equal(capture.untrusted?.schema, 'semio.mcp.untrusted-content/v1')
    assert.ok(typeof inner?.instanceId === 'string' && inner.instanceId)
    assert.equal(String(inner.capture?.identity?.appInstanceId), inner.instanceId)
    assert.ok(inner.capture?.state?.selection != null)
    eligible.push({ window:window.windowId, instance:inner.instanceId, artifact:inner.artifactRef })
  }
  assert.ok(eligible.length >= 2, 'Two mounted Note windows with actual instance selection captures are required')
  const [a,b] = eligible
  for (const [chosen, other] of [[a,b],[b,a]]) {
    await focus(chosen.window); changed = true
    await eventually(async () => (await read('semio://window')).activeWindowId === chosen.window)
    const active = await read('semio://ui/selection')
    assert.equal(active.windowId, chosen.window)
    assert.equal(active.selectionStatus, 'available')
    assert.equal(active.untrusted.content.instanceId, chosen.instance)
    assert.equal(String(active.untrusted.content.capture.identity.appInstanceId), chosen.instance)
    const alternate = await read(`semio://ui/selection/${other.window}`)
    assert.equal(alternate.activeWindowId, chosen.window)
    assert.equal(alternate.untrusted.content.instanceId, other.instance)
    assert.equal(String(alternate.untrusted.content.capture.identity.appInstanceId), other.instance)
    assert.equal((await read('semio://window')).activeWindowId, chosen.window)
    assert.ok(await page.locator('[data-window-id]').evaluateAll((nodes,id) => nodes.some(node => node.getAttribute('data-window-id') === id), chosen.window))
  }
  console.log('PASS: mounted Note focus and real local-interaction captures')
} finally {
  try { if (changed && initial !== undefined) { await focus(initial); await eventually(async () => (await read('semio://window')).activeWindowId === initial) } }
  finally { if (browser) await browser.close(); await client.close() }
}
