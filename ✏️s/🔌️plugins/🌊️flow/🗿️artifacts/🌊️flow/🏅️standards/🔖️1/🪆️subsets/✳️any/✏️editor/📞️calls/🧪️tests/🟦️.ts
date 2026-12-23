/** 🔮️ Renames the called functions of the shared cases a second way, over the parsed values instead of the text. */
import { expect, test } from "bun:test"
import fixture from "./🧫️fixtures/🔣️.json"

const retarget = (value: unknown, renamed: ReadonlyMap<string, string>): unknown => {
  if (Array.isArray(value)) return value.map((entry) => retarget(entry, renamed))
  if (value === null || typeof value !== "object") return value
  return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, key === "function" ? (renamed.get(String(entry)) ?? entry) : retarget(entry, renamed)]))
}

test.each(fixture.renames.map((row) => [row.name, row] as const))("%s", (_, row) => {
  expect(JSON.stringify(retarget(JSON.parse(row.value), new Map(row.renamed as [string, string][])))).toBe(row.expected)
})

test.each(fixture.pastes.map((row) => [row.name, row] as const))("%s", (_, row) => {
  const renamed = new Map(row.copied.map((id) => [id, `${id}-copy`]))
  const calls = row.document.filter((node) => renamed.has(node.id)).map((node) => {
    const params = node.params as Record<string, string>
    const held = retarget(JSON.parse(params.params ?? params.tree!), renamed) as { function?: string; neurons?: { params: { function: string } }[] }
    return [renamed.get(node.id)!, held.function ?? held.neurons![0]!.params.function]
  })
  expect(Object.fromEntries(calls)).toEqual(row.calls)
})
