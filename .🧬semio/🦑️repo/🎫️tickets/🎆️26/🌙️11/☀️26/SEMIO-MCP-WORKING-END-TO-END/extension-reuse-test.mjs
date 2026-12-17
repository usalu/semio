import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { resolve, dirname } from 'node:path'
const root = resolve(dirname(fileURLToPath(import.meta.url)), ...Array(7).fill('..'))
const dir = resolve(root, '🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🔍️resolution')
const { hubProgramReuseMatchesV1 } = await import(pathToFileURL(resolve(dir, '🟦️.ts')).href)
const cases = JSON.parse(await readFile(resolve(dir, '🧪️tests/reuse-cases.json'), 'utf8'))
for (const row of cases) assert.equal(hubProgramReuseMatchesV1(row.loaded, row.requested), row.reuse, row.id)
console.log(`Node: ${cases.length} generation and peer reuse cases passed`)
