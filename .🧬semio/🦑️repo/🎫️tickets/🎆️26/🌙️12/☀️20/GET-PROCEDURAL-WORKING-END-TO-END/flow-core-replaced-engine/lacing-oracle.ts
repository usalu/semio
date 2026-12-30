import { expect, test } from "bun:test"
import { isEqual, last, max, sortBy, sum, times, uniqWith } from "lodash-es"
import fixture from "../🧫️fixtures/🪢️lacing.json"

type Json = number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }

const number = (value: number): Entry => ({ $schema: "number", value })
const listOf = (items: Json[]): Entry => ({ $schema: "list", ...Object.fromEntries(items.map((item, index) => [String(index), item])) })
const itemsOf = (value: Json): Json[] | undefined =>
  typeof value === "object" && value.$schema === "list" ? sortBy(Object.keys(value).filter(key => /^\d+$/.test(key)), Number).map(key => value[key]!) : undefined

const outputsOf: Record<string, readonly string[]> = { "law.split": ["low", "high"], "law.spread": ["0", "1"] }

function run(operator: string, inputs: Entry, computed: Entry[]): Entry {
  const read = (value: Json | undefined) => (value as Entry).value as number
  if (operator === "law.total") {
    computed.push(inputs)
    return number(sum(itemsOf(inputs.list!)!.map(read)))
  }
  const laced = Object.entries(inputs).flatMap(([name, value]) => {
    const items = itemsOf(value)
    return items === undefined ? [] : [{ name, items }]
  })
  if (laced.length === 0) {
    computed.push(inputs)
    if (operator === "law.sum") return number(read(inputs.a) + read(inputs.b))
    if (read(inputs.a) < 0) throw new Error("invalid input: negative")
    return number(Math.sqrt(read(inputs.a)))
  }
  const count = laced.some(entry => entry.items.length === 0) ? 0 : max(laced.map(entry => entry.items.length))!
  return listOf(
    times(count, index => {
      const single = { ...inputs, ...Object.fromEntries(laced.map(entry => [entry.name, entry.items[index] ?? last(entry.items)!])) }
      try {
        return run(operator, single, computed)
      } catch (error) {
        throw new Error(`item ${index}: ${(error as Error).message}`)
      }
    }),
  )
}

test("the lacing fixture agrees with a lodash longest-list oracle", () => {
  for (const row of fixture.cases) {
    const computed: Entry[] = []
    const evaluate = () => run(row.operator, row.inputs as unknown as Entry, computed)
    if (row.error === undefined) {
      const answer = evaluate()
      const names = outputsOf[row.operator]
      expect(names === undefined ? { number: answer } : Object.fromEntries(names.map(name => [name, answer])), row.name).toEqual(row.output as unknown as Record<string, Entry>)
    }
    else expect(evaluate, row.name).toThrow(row.error)
    expect(uniqWith(computed, isEqual).length, row.name).toBe(row.runs)
  }
})
