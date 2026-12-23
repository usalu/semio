// 🧾️ The acceptance check of the soak and kill runs: every acknowledged edit id is in the newest stored record of its document.
import {readFileSync} from 'node:fs'
export function missing(folder, acknowledged) {
  const log = readFileSync(folder + '/.semio/events.semio'), newest = new Map()
  for (let at = 0; at + 24 <= log.length; ) {
    const length = Number(log.readBigUInt64LE(at + 8)), payload = log.subarray(at + 24, at + 24 + length)
    if (payload.length < length) break
    newest.set(payload.subarray(13, 13 + payload.readUInt32LE(9)).toString(), payload)
    at += 24 + length
  }
  return [...acknowledged].flatMap(([document, ids]) => ids.filter(id => !newest.get(document)?.includes(id)).map(id => `${document}:${id}`))
}
