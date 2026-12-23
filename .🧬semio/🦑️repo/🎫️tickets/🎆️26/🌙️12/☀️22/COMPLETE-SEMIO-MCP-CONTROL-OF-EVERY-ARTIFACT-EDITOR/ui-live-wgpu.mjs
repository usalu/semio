// SEMIO_WGPU_BINARY: the native `semio-wgpu-native` shell, started here; it finds the gateway's offer by itself
// SEMIO_LIVE_FOLDER: an empty workspace folder for the gateway; SEMIO_GATEWAY: a gateway binary instead of `.mcp.json`
// SEMIO_PLUGIN_CATALOG, SEMIO_PLUGIN_FILTER, SEMIO_PLUGIN_MODULES: handed to the shell
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { createWriteStream, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { openSemio } from './mcp-client.mjs'
import { runCapabilities } from './ui-live-common.mjs'

const required = name => { assert.ok(process.env[name], `Set ${name}`); return process.env[name] }
const folder = required('SEMIO_LIVE_FOLDER')
mkdirSync(folder, { recursive: true })
const { client, close } = await openSemio(folder, join(folder, 'gateway.log'), { gateway: process.env.SEMIO_GATEWAY })
const shell = spawn(required('SEMIO_WGPU_BINARY'), [], { env: { ...process.env, S_AGENT_BRIDGE_DIR: join(folder, 'bridge') }, stdio: ['ignore', 'pipe', 'pipe'] })
const log = createWriteStream(join(folder, 'shell.log'))
shell.stdout.pipe(log)
shell.stderr.pipe(log)
try {
  for (const deadline = Date.now() + 180000; ;) {
    const answer = (await client.callTool({ name: 'ui_state', arguments: {} })).structuredContent
    if (answer.shell === 'attached') break
    assert.ok(shell.exitCode === null, `The native shell exited with ${shell.exitCode}; see shell.log`)
    assert.ok(Date.now() < deadline, 'The native shell did not attach to /bridge')
    await delay(500)
  }
  await runCapabilities(client, 'wgpu', join(import.meta.dirname, '🗑️generated', 'shells'))
} finally {
  shell.kill()
  await close()
}
