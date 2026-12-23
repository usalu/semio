/** 🐚️ node page.mjs serve|build: copies react-page into the coherent source copy, whose packages it must resolve, and starts Vite there. Serving happens only through the app's preview (`note-react-agent`). */
import { spawn } from 'node:child_process'
import { cpSync, mkdirSync, readdirSync } from 'node:fs'
import { homedir } from 'node:os'
import { join, resolve } from 'node:path'

const root = resolve(import.meta.dirname, '../../../../../../..')
const src = join(root, '.cache/native-mcp/src')
const live = join(import.meta.dirname, '🗑️generated/shells/live')
const page = join(src, '.🧬semio/agent-page')
mkdirSync(join(live, 'bridge'), { recursive: true })
cpSync(join(import.meta.dirname, 'react-page'), page, { recursive: true })
const runtimes = join(homedir(), 'Library/Caches/semio/runtimes/bun')
const bun = process.env.SEMIO_BUN ?? join(runtimes, readdirSync(runtimes).sort().at(-1), 'bun')
const env = { ...process.env, PAGE_SOURCE: src, PAGE_CACHE: join(live, 'vite'), S_AGENT_BRIDGE_DIR: join(live, 'bridge'), SEMIO_LANGUAGE: 'en' }
const mode = process.argv[2] === 'build' ? ['build', '--outDir', join(live, 'dist')] : []
const child = spawn(bun, [join(src, 'node_modules/vite/bin/vite.js'), ...mode, '--config', join(page, 'vite.config.ts'), '--configLoader', 'native'], { cwd: page, env, stdio: 'inherit' })
for (const signal of ['SIGINT', 'SIGTERM']) process.on(signal, () => child.kill(signal))
child.on('exit', code => process.exit(code ?? 1))
