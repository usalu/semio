/** 🔮️ Computes the shared logic cases with lodash and the JavaScript runtime as an independent check of the Rust operators. */
import { expect, test } from "bun:test"
import every from "lodash/every"
import isEqualWith from "lodash/isEqualWith"
import some from "lodash/some"
import fixture from "./🧫️fixtures/🔣️.json"
import translations from "../🌐️translations/🔣️.json"

type Wire = any
type Row = { id: string; operator: string; input: Record<string, Wire>; output?: Record<string, Wire>; refusal?: string }

class Refusal extends Error {}
const refuse = (message: string): never => {
  throw new Refusal(`invalid input: ${message}`)
}

const EMPTY = { $schema: "empty" }
const schemaOf = (value: Wire): string => {
  if (value === undefined || value === null) return "empty"
  if (typeof value === "object") return value.$schema ?? "dictionary"
  return { boolean: "boolean", number: "number", string: "text" }[typeof value as "boolean" | "number" | "string"]
}
const atom = (value: Wire): Wire => (value !== null && typeof value === "object" ? value.value : value)
const entries = (value: Wire): [string, Wire][] => Object.entries(value).filter(([key]) => key !== "$schema")
const ordered = (value: Wire): Wire[] => entries(value).sort(([a], [b]) => Number(a) - Number(b)).map(([, item]) => item)
const isEmpty = (value: Wire): boolean => {
  const schema = schemaOf(value)
  if (schema === "empty") return true
  if (schema === "text") return atom(value) === ""
  return (schema === "list" || schema === "dictionary") && entries(value).length === 0
}
const plain = (value: Wire): Wire => {
  if (value === undefined || value === null || value.$schema === "empty") return null
  if (typeof value !== "object") return value
  if (["number", "text", "boolean"].includes(value.$schema)) return value.value
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, key === "$schema" ? item : plain(item)]))
}

function compute(operator: string, input: Record<string, Wire>): Record<string, Wire> {
  const number = (key: string, fallback: number): number => {
    const value = key in input ? atom(input[key]) : fallback
    return typeof value === "number" ? value : refuse(`${key} expects a finite number`)
  }
  const boolean = (key: string, fallback: boolean): boolean => {
    const value = key in input ? atom(input[key]) : fallback
    return typeof value === "boolean" ? value : refuse(`${key} expects a boolean`)
  }
  const text = (key: string, fallback: string): string => {
    const value = key in input ? atom(input[key]) : fallback
    return typeof value === "string" ? value : refuse(`${key} expects a text`)
  }
  const truth = (value: boolean) => ({ boolean: { $schema: "boolean", value } })
  const result = (value: Wire) => ({ result: value === undefined || value === null ? EMPTY : value })
  const slots = (): Wire[] => ordered(input.items ?? {})
  const flags = (values: Wire[], label: string): boolean[] => values.map((value) => (typeof atom(value) === "boolean" ? atom(value) : refuse(`${label} expects booleans`)))
  const equal = (): boolean => {
    const tolerance = number("tolerance", 0)
    if (tolerance < 0) refuse("tolerance must not be negative")
    return isEqualWith(plain(input.a), plain(input.b), (a: Wire, b: Wire) => (typeof a === "number" && typeof b === "number" ? Math.abs(a - b) <= tolerance : undefined))
  }
  const ordering = (holds: (a: number, b: number) => boolean) => truth(holds(number("a", 0), number("b", 0)))
  const binary = (holds: (a: boolean, b: boolean) => boolean) => truth(holds(boolean("a", false), boolean("b", false)))
  const listed = () => flags(ordered(input.list ?? {}), "list")

  switch (operator.slice("logic.".length)) {
    case "greater": return ordering((a, b) => a > b)
    case "less": return ordering((a, b) => a < b)
    case "greaterOrEqual": return ordering((a, b) => a >= b)
    case "lessOrEqual": return ordering((a, b) => a <= b)
    case "equal": return truth(equal())
    case "notEqual": return truth(!equal())
    case "between": {
      const [value, low, high] = [number("value", 0), number("low", 0), number("high", 1)]
      if (low > high) refuse("low is greater than high")
      return truth(boolean("inclusive", true) ? low <= value && value <= high : low < value && value < high)
    }
    case "not": return { booleanOut: { $schema: "boolean", value: !boolean("boolean", false) } }
    case "and": return truth(every(flags(slots(), "items"), Boolean))
    case "or": return truth(some(flags(slots(), "items"), Boolean))
    case "xor": return truth(flags(slots(), "items").reduce((odd, flag) => odd !== flag, false))
    case "nand": return binary((a, b) => !(a && b))
    case "nor": return binary((a, b) => !(a || b))
    case "implies": return binary((a, b) => !a || b)
    case "all": return truth(every(listed(), Boolean))
    case "any": return truth(some(listed(), Boolean))
    case "none": return truth(!some(listed(), Boolean))
    case "countTrue": return { count: { $schema: "number", value: listed().filter(Boolean).length } }
    case "firstTrue": return { index: { $schema: "number", value: listed().indexOf(true) } }
    case "select": return result(boolean("condition", false) ? input.whenTrue : input.whenFalse)
    case "switch": {
      const index = number("index", 0)
      if (!Number.isInteger(index)) refuse("index expects a whole number")
      return result(ordered(input.cases ?? {})[index] ?? input.default)
    }
    case "match": {
      const key = "key" in input ? atom(input.key) : ""
      if (!["string", "number", "boolean"].includes(typeof key)) refuse("key expects a text, number or boolean")
      const table = input.dictionary ?? { $schema: "dictionary" }
      if (["list", "number", "text", "boolean"].includes(table.$schema)) refuse("dictionary expects a dictionary")
      const found = String(key) !== "$schema" && Object.hasOwn(table, String(key)) ? table[String(key)] : undefined
      if (found === undefined) return result(input.default)
      return result(typeof found === "object" ? found : { $schema: schemaOf(found), value: found })
    }
    case "coalesce": return result(slots().find((value) => !isEmpty(value)))
    case "gate": return result(boolean("open", true) ? input.value : undefined)
    case "assert": {
      if (!boolean("condition", true)) refuse(text("message", "") || "assertion failed")
      return result(input.value)
    }
    case "try": return result(schemaOf(input.value) === "error" ? input.fallback : input.value)
    case "isError": return truth(schemaOf(input.value) === "error")
    case "errorMessage": return { message: { $schema: "text", value: schemaOf(input.value) === "error" ? input.value.message : "" } }
    case "isEmpty": return truth(isEmpty(input.value))
    case "isNumber": return truth(schemaOf(input.value) === "number")
    case "isText": return truth(schemaOf(input.value) === "text")
    case "isBoolean": return truth(schemaOf(input.value) === "boolean")
    case "isList": return truth(schemaOf(input.value) === "list")
    case "isDictionary": return truth(schemaOf(input.value) === "dictionary")
    case "hasSchema": {
      const schema = text("schema", "")
      return truth(schemaOf(input.value) === schema)
    }
    case "typeOf": return { type: { $schema: "text", value: schemaOf(input.value) } }
    default: throw new Error(`no oracle for ${operator}`)
  }
}

const rows = fixture as Row[]

test.each(rows.map((row) => [row.id, row] as const))("%s", (_, row) => {
  let actual: Partial<Row>
  try {
    actual = { output: compute(row.operator, row.input) }
  } catch (error) {
    if (!(error instanceof Refusal)) throw error
    actual = { refusal: error.message }
  }
  expect(actual).toEqual(row.refusal === undefined ? { output: row.output } : { refusal: row.refusal })
})

test("every translated operator has cases", () => {
  expect(new Set(rows.map((row) => row.operator))).toEqual(new Set(Object.keys(translations).filter((key) => !key.startsWith("logic.template."))))
  expect(new Set(rows.map((row) => row.id)).size).toBe(rows.length)
})
