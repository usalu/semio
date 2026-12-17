import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { resolve, dirname } from 'node:path'
const root = resolve(dirname(fileURLToPath(import.meta.url)), ...Array(7).fill('..'))
const dir = resolve(root, '🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🔍️resolution')
const { hubCatalogClosureV1 } = await import(pathToFileURL(resolve(dir, '🟦️.ts')).href)
const cases = JSON.parse(await readFile(resolve(dir, '🧪️tests/closure-cases.json'), 'utf8'))
for (const row of cases) {
  const actual = hubCatalogClosureV1({ schema:'semio.test.catalog', generationId:'fixture', modules:row.modules }, row.root)?.map(entry => entry.pluginId) ?? null
  assert.deepEqual(actual, row.expected, row.id)
}
console.log(`Node: ${cases.length} closure cases passed`)
