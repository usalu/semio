import { expect, test } from "bun:test"
import { every, isEqual, some } from "lodash-es"
import fixture from "../🧫️fixtures/🧮️operators/🔣️.json"

type Json = null | boolean | number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }
type Case = { id: string; operator: string; input: Entry; output?: Json; error?: string }

const boolean = (value: boolean): Entry => ({ $schema: "boolean", value })

function run(operator: string, input: Entry): Entry {
  const value = (key: string) => (input[key] as Entry).value
  const a = () => value("a") as number
  const b = () => value("b") as number
  const pair = () => [value("a") as boolean, value("b") as boolean]
  switch (operator) {
    case "logic.less": return { boolean: boolean(a() < b()) }
    case "logic.greaterOrEqual": return { boolean: boolean(!(a() < b())) }
    case "logic.lessOrEqual": return { boolean: boolean(!(a() > b())) }
    case "logic.equal": {
      const tolerance = input.tolerance === undefined ? 0 : (value("tolerance") as number)
      if (tolerance < 0) throw new Error("tolerance must not be negative")
      return { boolean: boolean(isEqual(a(), b()) || Math.abs(a() - b()) <= tolerance) }
    }
    case "logic.and": return { boolean: boolean(every(pair())) }
    case "logic.or": return { boolean: boolean(some(pair())) }
    case "logic.xor": return { boolean: boolean(pair().filter(Boolean).length === 1) }
    case "logic.select": return { selected: input[value("condition") ? "a" : "b"]! }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

test("the logic operator fixture agrees with lodash", () => {
  for (const row of fixture.cases as unknown as Case[]) {
    if (row.error === undefined) expect(run(row.operator, row.input), row.id).toEqual(row.output as Entry)
    else expect(() => run(row.operator, row.input), row.id).toThrow(row.error)
  }
})
