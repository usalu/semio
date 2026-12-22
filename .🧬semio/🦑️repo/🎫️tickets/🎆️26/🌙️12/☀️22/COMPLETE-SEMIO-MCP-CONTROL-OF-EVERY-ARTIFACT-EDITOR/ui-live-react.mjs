// SEMIO_SHELL_URL: a local React shell dev server started with S_AGENT_BRIDGE_DIR=<SEMIO_LIVE_FOLDER>/bridge
// SEMIO_LIVE_FOLDER: an empty workspace folder for the gateway
import assert from 'node:assert/strict'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright'
import { openSemio } from './mcp-client.mjs'
import { runCapabilities } from './ui-live-common.mjs'

const required = name => { assert.ok(process.env[name], `Set ${name}`); return process.env[name] }
const url = new URL(required('SEMIO_SHELL_URL'))
assert.ok(['127.0.0.1', 'localhost', '::1'].includes(url.hostname), 'Use a local dev server')
const generated = join(import.meta.dirname, '🗑️generated', 'C')
const { client, close } = await openSemio(required('SEMIO_LIVE_FOLDER'), join(required('SEMIO_LIVE_FOLDER'), 'gateway.log'))
let browser
try {
  browser = await chromium.launch({ headless: true })
  const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: 'en-US' })).newPage()
  await page.goto(url.href, { waitUntil: 'domcontentloaded' })
  for (const deadline = Date.now() + 180000; ;) {
    const answer = (await client.callTool({ name: 'ui_state', arguments: {} })).structuredContent
    if (answer.shell === 'attached') break
    assert.ok(Date.now() < deadline, 'The browser shell did not attach to /bridge')
    await delay(500)
  }
  await runCapabilities(client, 'react', generated)
} finally {
  if (browser) await browser.close()
  await close()
}
