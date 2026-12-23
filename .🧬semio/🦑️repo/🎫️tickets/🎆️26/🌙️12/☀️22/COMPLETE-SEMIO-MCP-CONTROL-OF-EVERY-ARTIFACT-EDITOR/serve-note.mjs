/** 🗒️ Serves the Note React playground on port 6080 with a private agent-bridge folder and the components already built: node serve-note.mjs [live folder]; SEMIO_SERVE_ROOT: a coherent copy of the sources, served with bun alone because `repo` must not run there. Node is the program because macOS keeps `sh` and `repo` out of Documents when the desktop app starts them. */
import { spawn } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '../../../../../../..')
const live = process.argv[2] ?? join(import.meta.dirname, '🗑️generated/shells/live')
const served = process.env.SEMIO_SERVE_ROOT
const launcher = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-native-dev.ts'
const script = '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts'
for (const name of ['bridge', 'serve']) mkdirSync(join(live, name), { recursive: true })
const env = { ...process.env, PATH: `${join(process.env.HOME, '.local/bin')}:${process.env.PATH}`, S_AGENT_BRIDGE_DIR: join(live, 'bridge'), S_LOCAL_ONLY: '1', SEMIO_DEV_STALE_COMPONENT_POLICY: 'serve', SEMIO_VITE_HMR: '0', SEMIO_LANGUAGE: 'en', DRAW_NATIVE_BUILD_MODE: 'prototype' }
const child = served
  ? spawn('repo', ['tools', 'exec', '--light', 'bun', '--', join(import.meta.dirname, 'serve-copy.ts'), served, join(live, 'serve'), script, 'serve', 'note', 'react', 'prototype'], { cwd: root, env, stdio: 'inherit' })
  : spawn('repo', ['tools', 'exec', '--light', 'bun', '--', launcher, join(live, 'serve'), `serve-${Date.now()}`, script, 'serve', 'note', 'react', 'prototype'], { cwd: root, env, stdio: 'inherit' })
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => child.kill(signal))
child.on('error', error => { console.error(error); process.exit(1) })
child.on('exit', code => process.exit(code ?? 1))
