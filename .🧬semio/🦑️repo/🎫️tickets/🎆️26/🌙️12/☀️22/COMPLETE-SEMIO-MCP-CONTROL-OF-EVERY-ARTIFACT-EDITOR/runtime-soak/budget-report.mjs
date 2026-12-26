// ⚖️ The largest operation stock one command took in a gateway log (`SEMIO_ESCROW_TRACE`), and the document size one budget then holds: node budget-report.mjs <server.log> <events.semio>.
import {readFileSync} from 'node:fs'
const [log, events] = process.argv.slice(2)
let items = 0, copy = 0, release = 0, commands = 0
for (const [, a, b, c] of readFileSync(log, 'utf8').matchAll(/command spent=Some\(\[(\d+), (\d+), (\d+)\]\)/g)) { commands++; items = Math.max(items, +a); copy = Math.max(copy, +b); release = Math.max(release, +c) }
const stored = readFileSync(events)
let at = 0, newest = 0
while (at + 24 <= stored.length) { const length = Number(stored.readBigUInt64LE(at + 8)), payload = stored.subarray(at + 24, at + 24 + length); if (payload.subarray(13, 13 + payload.readUInt32LE(9)).toString() === 'n1') newest = length; at += 24 + length }
const worst = Math.max(copy, release)
console.log('commands', commands, 'largest command: items', items, 'copy', copy, 'release', release, 'bytes; stored n1 record', newest, 'bytes')
if (!commands) { console.log('VERDICT no command budget readings'); process.exit(1) }
console.log('per stored byte', (worst / newest).toFixed(1), '-> largest document at 536870912 bytes of budget (assuming linear):', Math.floor(536870912 / (worst / newest)), 'stored bytes')
console.log('VERDICT', `largest command copy ${copy} release ${release} bytes, largest document about ${Math.floor(536870912 / (worst / newest))} stored bytes`)
