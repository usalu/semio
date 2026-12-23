/** 🔬️ Opens the shell in headless Chrome, runs the MCP calls of SEMIO_PROBE (`[[tool, arguments, stateKeys?], …]`) and prints each answer, what changed on screen and the named state rows. */
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright'
import { openSemio } from './mcp-client.mjs'
import { pageDifference, pageSnapshot } from './ui-live-common.mjs'

const folder = process.env.SEMIO_LIVE_FOLDER
const { client, close } = await openSemio(folder, join(folder, 'gateway.log'), { gateway: process.env.SEMIO_GATEWAY })
const browser = await chromium.launch({ headless: true, channel: process.env.SEMIO_BROWSER_CHANNEL })
try {
  const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: 'en-US' })).newPage()
  if (process.env.SEMIO_PING_AFTER_FRAMES) await page.addInitScript(() => {
    const send = WebSocket.prototype.send
    WebSocket.prototype.send = function (data) {
      send.call(this, data)
      if (this.url.endsWith('/bridge') && data.byteLength > 1) for (const after of [150, 400, 700, 1100, 1600]) setTimeout(() => this.readyState === WebSocket.OPEN && send.call(this, new Uint8Array([7])), after)
    }
  })
  page.on('console', message => message.text().startsWith('DBG') && console.log(message.text()))
  await page.goto(process.env.SEMIO_SHELL_URL, { waitUntil: 'domcontentloaded' })
  const call = async (name, args) => (await client.callTool({ name, arguments: args })).structuredContent
  while ((await call('ui_state', {})).shell !== 'attached') await delay(500)
  await delay(2000)
  let number = 0
  for (const [tool, args, keys] of JSON.parse(process.env.SEMIO_PROBE)) {
    const before = await pageSnapshot(page)
    const answer = await call(tool, args)
    await delay(1000)
    const state = (await call('ui_state', {})).untrusted.content
    const { untrusted, catalog, ...head } = answer
    console.log(`\n== ${tool} ${JSON.stringify(args)}\n${JSON.stringify(head).slice(0, 1500)}\npage ${JSON.stringify(pageDifference(before, await pageSnapshot(page)))}`)
    for (const key of keys ?? []) console.log(`${key} ${JSON.stringify(key === '*' ? Object.keys(state) : state[key])?.slice(0, 1500)}`)
    if (process.env.SEMIO_SHOTS) writeFileSync(join(process.env.SEMIO_SHOTS, `probe-${number++}.png`), await page.screenshot())
  }
} finally {
  await browser.close()
  await close()
}
