// 🧊️ The `ui_command` checks against the native wgpu shell with the real note plugin of a taken set.
// SEMIO_SET: a set folder (`gateway`, `catalog/`, `note/`); SEMIO_WGPU_BINARY: the built `semio-wgpu-native`
// SEMIO_LIVE_FOLDER: a new folder for the workspace, the plugin modules and the logs
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { createHash } from 'node:crypto'
import { constants, copyFileSync, createWriteStream, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { openSemio, repoRoot } from './mcp-client.mjs'
import { runCapabilities } from './ui-live-common.mjs'

const required = name => { assert.ok(process.env[name], `Set ${name}`); return resolve(process.env[name]) }
const set = required('SEMIO_SET')
const binary = required('SEMIO_WGPU_BINARY')
const folder = required('SEMIO_LIVE_FOLDER')
const modules = join(folder, 'modules')

/** 📁️ The plugin-modules root the native shell loads: `runtime.json` plus one folder per completed component. */
function stageModules() {
  const { models: [model] } = JSON.parse(readFileSync(join(set, 'note', 'location.local-test.json'), 'utf8'))
  mkdirSync(join(modules, model.pluginId), { recursive: true })
  for (const file of ['📦️component.wasm', '🔣️.json']) copyFileSync(join(model.root, file), join(modules, model.pluginId, file), constants.COPYFILE_FICLONE)
  const row = { pluginId: model.pluginId, wasmSha256: createHash('sha256').update(readFileSync(join(modules, model.pluginId, '📦️component.wasm'))).digest('hex'), wasmPath: `${model.pluginId}/📦️component.wasm`, descriptorPath: `${model.pluginId}/🔣️.json`, consumes: [] }
  writeFileSync(join(modules, '🔣️runtime.json'), JSON.stringify({ version: 1, variant: model.pluginId, profile: 'prototype', modules: [row] }))
}

stageModules()
if (process.argv[2] === '--modules-only') process.exit()
const workspace = join(folder, 'workspace')
mkdirSync(workspace, { recursive: true })
const { client, close } = await openSemio(workspace, join(folder, 'gateway.log'), { gateway: join(set, 'gateway'), catalog: join(set, 'catalog') })
const kept = Object.fromEntries(['HOME', 'PATH', 'TMPDIR', 'LANG', 'USER'].filter(name => process.env[name]).map(name => [name, process.env[name]]))
const env = { ...kept, S_AGENT_BRIDGE_DIR: join(workspace, 'bridge'), SEMIO_PLUGIN_MODULES: modules, SEMIO_RUNTIME_ASSETS: repoRoot, SEMIO_LANGUAGE: 'en' }
const shell = spawn(binary, ['--plugin', 'note'], { cwd: folder, env, stdio: ['ignore', 'pipe', 'pipe'] })
const log = createWriteStream(join(folder, 'shell.log'))
shell.stdout.pipe(log, { end: false })
shell.stderr.pipe(log, { end: false })
try {
  const started = Date.now()
  for (;;) {
    const answer = (await client.callTool({ name: 'ui_state', arguments: {} })).structuredContent
    if (answer.shell === 'attached') break
    assert.ok(shell.exitCode === null, `The native shell exited with ${shell.exitCode}; see ${join(folder, 'shell.log')}`)
    assert.ok(Date.now() - started < 600000, `The native shell did not attach to /bridge; see ${join(folder, 'shell.log')}`)
    await delay(1000)
  }
  console.log(`attached after ${Math.round((Date.now() - started) / 1000)} s`)
  await runCapabilities(client, 'wgpu', folder)
  console.log(`checks done after ${Math.round((Date.now() - started) / 1000)} s; results: ${join(folder, 'ui-live-wgpu.json')}`)
} finally {
  shell.kill()
  await close()
}
