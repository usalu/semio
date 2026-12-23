// 🫙️ The held-escrow law of the acceptance runs: what a guest holds after any command equals what it held before its first repeated command. Needs SEMIO_ESCROW_TRACE=1.
import {readFileSync} from 'node:fs'
export function leaks(log) {
  const start = new Map(), grown = []
  let commands = 0
  for (const [, instance, held] of readFileSync(log, 'utf8').matchAll(/escrow instance=(\d+) held=Some\((\[[^\]]*\])\)/g)) {
    commands++
    if (!start.has(instance)) start.set(instance, held)
    else if (start.get(instance) !== held) grown.push(`instance ${instance}: ${start.get(instance)} -> ${held}`)
  }
  return {commands, grown}
}
