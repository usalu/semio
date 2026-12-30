import { expect, test } from "bun:test"
import { has, omit, size, sortBy } from "lodash-es"
import fixture from "../🧫️fixtures/🧮️operators/🔣️.json"

type Json = null | boolean | number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }
type Case = { id: string; operator: string; input: Entry; output?: Json; error?: string }

function run(operator: string, input: Entry): Entry {
  const entries = omit(input.dictionary as Entry, "$schema")
  const key = () => (input.key as Entry).value as string
  switch (operator) {
    case "dictionary.keys": return { keys: { $schema: "list", ...Object.fromEntries(sortBy(Object.keys(entries)).map((name, index) => [String(index), { $schema: "text", value: name }])) } }
    case "dictionary.set": {
      if (key() === "$schema") throw new Error("the key $schema is reserved")
      return { dictionaryOut: { ...(input.dictionary as Entry), [key()]: input.value! } }
    }
    case "dictionary.has": return { exists: { $schema: "boolean", value: has(entries, key()) } }
    case "dictionary.size": return { count: { $schema: "number", value: size(entries) } }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

test("the dictionary operator fixture agrees with lodash", () => {
  for (const row of fixture.cases as unknown as Case[]) {
    if (row.error === undefined) expect(run(row.operator, row.input), row.id).toEqual(row.output as Entry)
    else expect(() => run(row.operator, row.input), row.id).toThrow(row.error)
  }
})
