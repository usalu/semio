// 🧾️ The acceptance check of the soak and kill runs: every acknowledged edit id is in one of the stored records of its document
// (records append; a record holds what its save added, not the whole document).
import {readFileSync} from 'node:fs'
export function missing(folder, acknowledged) {
  const log = readFileSync(folder + '/.semio/events.semio'), stored = new Map()
  for (let at = 0; at + 24 <= log.length; ) {
    const length = Number(log.readBigUInt64LE(at + 8)), payload = log.subarray(at + 24, at + 24 + length)
    if (payload.length < length) break
    const document = payload.subarray(13, 13 + payload.readUInt32LE(9)).toString()
    stored.set(document, [...(stored.get(document) ?? []), payload])
    at += 24 + length
  }
  return [...acknowledged].flatMap(([document, ids]) => ids.filter(id => !stored.get(document)?.some(record => record.includes(id))).map(id => `${document}:${id}`))
}
