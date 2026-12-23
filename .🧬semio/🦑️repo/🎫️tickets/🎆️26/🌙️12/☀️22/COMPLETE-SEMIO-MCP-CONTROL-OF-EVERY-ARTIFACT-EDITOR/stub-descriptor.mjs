// 🧪️ The stub emitter of test-packing.sh: writes a committed descriptor pair, moved to the app channel the verifier speaks, and a placeholder actor. Usage: bun stub-descriptor.mjs <descriptor folder> <out folder>
import {readFileSync, writeFileSync} from 'node:fs'
import {join, resolve} from 'node:path'

// the frozen source of set 1: the live tree can be half published while the test runs
const root = join(resolve(import.meta.dirname, '../../../../../../..'), '.cache/native-mcp/sets/1/src')
const {decodePackValue, encodePackValue, packUInt} = await import(join(root, '🧰️framework/🔨️modules/🎁️packs/🟦️.ts'))
const {APP_CHANNEL_VERSION} = await import(join(root, '🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts'))
const [from, to] = process.argv.slice(2)
const record = JSON.parse(readFileSync(join(from, '🔣️.json'), 'utf8'))
const packed = decodePackValue(readFileSync(join(from, '🛂️.descriptor.semio')))
const stale = packed.executionProtocol.appChannelVersion
const current = typeof stale === 'number' ? APP_CHANNEL_VERSION : packUInt(BigInt(APP_CHANNEL_VERSION))
record.executionProtocol.appChannelVersion = APP_CHANNEL_VERSION
writeFileSync(join(to, '🔣️.json'), JSON.stringify(record))
writeFileSync(join(to, '🛂️.descriptor.semio'), encodePackValue({...packed, executionProtocol: {appChannelVersion: current}}))
writeFileSync(join(to, '📦️actor.semio'), 'actor')
