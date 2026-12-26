// 🧠️ The memory gate of the unattended acceptance form (`SEMIO_MEMORY_GATE`): waits until the host reports pressure normal and at least 4.5 GB available, for at most 30 minutes.
import {execFileSync} from 'node:child_process'
export function reading() {
  const text = execFileSync('repo', ['capacity', 'status'], {encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 1 << 26})
  const match = text.match(/\[capacity\] (\d+) MB available of \d+ MB .*?pressure (\w+)/)
  return match ? {available: +match[1], pressure: match[2]} : null
}
export async function roomy() {
  if (!process.env.SEMIO_MEMORY_GATE) return
  const deadline = Date.now() + 30 * 60_000
  for (;;) {
    const now = reading()
    if (now && now.pressure === 'normal' && now.available >= 4608) return
    if (Date.now() > deadline) { console.log('VERDICT not run further, memory stayed short for 30 minutes', JSON.stringify(now)); process.exit(3) }
    console.log('waiting for memory', JSON.stringify(now))
    await new Promise(done => setTimeout(done, 60_000))
  }
}
if (process.argv[1]?.endsWith('memory.mjs')) await roomy()
