import { expect, test } from "bun:test"
import { includes, join, replace, split, toLower, trim } from "lodash-es"
import fixture from "../🧫️fixtures/🧮️operators/🔣️.json"

type Json = null | boolean | number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }
type Case = { id: string; operator: string; input: Entry; output?: Json; error?: string }

const text = (value: string): Entry => ({ $schema: "text", value })
const number = (value: number): Entry => ({ $schema: "number", value })

function run(operator: string, input: Entry): Entry {
  const value = (key: string, fallback?: Json) => (input[key] === undefined ? fallback : (input[key] as Entry).value)
  const string = (key: string, fallback?: string) => value(key, fallback) as string
  const listOf = (parts: string[]): Entry => ({ $schema: "list", ...Object.fromEntries(parts.map((part, index) => [String(index), text(part)])) })
  switch (operator) {
    case "text.lower": return { textOut: text(toLower(string("text"))) }
    case "text.trim": return { textOut: text(trim(string("text"))) }
    case "text.length": return { length: number([...string("text")].length) }
    case "text.contains": return { boolean: { $schema: "boolean", value: includes(string("text"), string("search")) } }
    case "text.replace": {
      if (string("search") === "") throw new Error("search text is empty")
      return { textOut: text(replace(string("text"), new RegExp(string("search").replace(/[.*+?^${}()|[\]\\]/g, "\\$&"), "g"), () => string("replacement"))) }
    }
    case "text.split": {
      const separator = string("separator", ",")
      return { parts: listOf(separator === "" ? [...string("text")] : split(string("text"), separator)) }
    }
    case "text.join": {
      const list = input.list as Entry
      return { text: text(join(Object.keys(list).filter(key => /^\d+$/.test(key)).sort((left, right) => Number(left) - Number(right)).map(key => (list[key] as Entry).value), string("separator", ", "))) }
    }
    case "text.format": {
      const decimals = value("decimals", 2) as number
      if (!Number.isInteger(decimals)) throw new Error("decimals must be a whole number")
      return { text: text((value("number") as number).toFixed(decimals)) }
    }
    case "text.parseNumber": {
      const parsed = Number(trim(string("text")))
      if (!Number.isFinite(parsed)) throw new Error("is not a number")
      return { number: number(parsed) }
    }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

test("the text operator fixture agrees with lodash", () => {
  for (const row of fixture.cases as unknown as Case[]) {
    if (row.error === undefined) expect(run(row.operator, row.input), row.id).toEqual(row.output as Entry)
    else expect(() => run(row.operator, row.input), row.id).toThrow(row.error)
  }
})
