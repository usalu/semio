// SEMIO_SHELL_URL: a local React shell dev server started with S_AGENT_BRIDGE_DIR=<SEMIO_LIVE_FOLDER>/bridge
// SEMIO_SHELL_OPEN=elsewhere: another browser opens SEMIO_SHELL_URL; SEMIO_GATEWAY: a gateway binary instead of `.mcp.json`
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
const generated = join(import.meta.dirname, '🗑️generated', 'shells')
const { client, close } = await openSemio(required('SEMIO_LIVE_FOLDER'), join(required('SEMIO_LIVE_FOLDER'), 'gateway.log'), {gateway: process.env.SEMIO_GATEWAY})
let browser
try {
  let page
  if (process.env.SEMIO_SHELL_OPEN !== 'elsewhere') {
    browser = await chromium.launch({ headless: true, channel: process.env.SEMIO_BROWSER_CHANNEL })
    page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: 'en-US' })).newPage()
    if (process.env.SEMIO_PING_AFTER_FRAMES) await page.addInitScript(() => {
      const send = WebSocket.prototype.send
      WebSocket.prototype.send = function (data) {
        send.call(this, data)
        if (this.url.endsWith("/bridge") && data.byteLength > 1) for (const after of [150, 400, 700, 1100, 1600]) setTimeout(() => this.readyState === WebSocket.OPEN && send.call(this, new Uint8Array([7])), after)
      }
    })
    await page.goto(url.href, { waitUntil: 'domcontentloaded' })
  }
  for (const deadline = Date.now() + 180000; ;) {
    const answer = (await client.callTool({ name: 'ui_state', arguments: {} })).structuredContent
    if (answer.shell === 'attached') break
    assert.ok(Date.now() < deadline, 'The browser shell did not attach to /bridge')
    await delay(500)
  }
  await runCapabilities(client, 'react', generated, page)
} finally {
  if (browser) await browser.close()
  await close()
}
