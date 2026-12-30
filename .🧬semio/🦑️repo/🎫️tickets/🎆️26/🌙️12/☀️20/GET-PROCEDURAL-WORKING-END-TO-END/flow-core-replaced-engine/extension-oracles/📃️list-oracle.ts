import { expect, test } from "bun:test"
import { chunk, fill, range, reverse, sortBy, times, unzip } from "lodash-es"
import fixture from "../🧫️fixtures/🧮️operators/🔣️.json"

type Json = null | boolean | number | string | { [key: string]: Json }
type Entry = { [key: string]: Json }
type Case = { id: string; operator: string; input: Entry; output?: Json; error?: string }

const number = (value: number): Entry => ({ $schema: "number", value })
const boolean = (value: boolean): Entry => ({ $schema: "boolean", value })
const listOf = (items: Json[]): Entry => ({ $schema: "list", ...Object.fromEntries(items.map((item, index) => [String(index), item])) })
const items = (list: Json): Json[] => sortBy(Object.keys(list as Entry).filter(key => /^\d+$/.test(key)), Number).map(key => (list as Entry)[key]!)
const scalar = (entry: Json | undefined): Json | undefined => (typeof entry === "object" && entry !== null ? (entry as Entry).value : entry)

function run(operator: string, input: Entry): Entry {
  const whole = (key: string, fallback?: number) => {
    const value = (scalar(input[key]) ?? fallback) as number
    if (!Number.isInteger(value)) throw new Error(`${key} must be a whole number`)
    return value
  }
  const count = (fallback: number) => {
    const value = whole("count", fallback)
    if (value < 0 || value > 100_000) throw new Error("count must lie between 0 and 100000")
    return value
  }
  const position = (index: number, length: number) => {
    if (index < 0 || index >= length) throw new Error("index out of range")
    return index
  }
  const finite = (values: number[]) => {
    if (!values.every(Number.isFinite)) throw new Error("the sequence leaves the finite numbers")
    return listOf(values.map(number))
  }
  const list = () => items(input.list!)
  switch (operator) {
    case "list.get": {
      const source = list()
      const start = whole("index")
      return Object.fromEntries(times(count(1), offset => [String(offset), source.at(scalar(input.wrap) ? (((start + offset) % source.length) + source.length) % source.length : position(start + offset, source.length))!]))
    }
    case "list.set": {
      const source = list()
      const index = position(whole("index"), source.length)
      return { listOut: listOf(source.map((item, at) => (at === index ? input.value! : item))) }
    }
    case "list.append": {
      const source = input.list as Entry
      const keys = Object.keys(source).filter(key => /^\d+$/.test(key)).map(Number)
      return { listOut: { ...source, [String(keys.length === 0 ? 0 : Math.max(...keys) + 1)]: input.value! } }
    }
    case "list.remove": {
      const source = list()
      const index = position(whole("index"), source.length)
      return { listOut: listOf(source.toSpliced(index, 1)) }
    }
    case "list.reverse": return { reversed: listOf(reverse(list())) }
    case "list.series": {
      const [start, step] = [scalar(input.start) as number, scalar(input.step) as number]
      return { series: finite(times(count(10), index => start + step * index)) }
    }
    case "list.range": {
      const [start, end, length] = [scalar(input.start) as number, scalar(input.end) as number, count(10)]
      return { range: finite(length < 2 ? times(length, () => start) : range(length).map(index => start + ((end - start) * index) / (length - 1))) }
    }
    case "list.sort": {
      const ascending = sortBy(list(), item => scalar(item) as number | string)
      return { sorted: listOf(scalar(input.descending) ? ascending.toReversed() : ascending) }
    }
    case "list.slice": {
      const source = list()
      const raw = whole("start")
      const start = raw < 0 ? raw + source.length : raw
      if (start < 0 || start > source.length) throw new Error("index out of range")
      return { sliced: listOf(source.slice(start, start + count(1))) }
    }
    case "list.concat": return { concatenated: listOf([...items(input.a!), ...items(input.b!)]) }
    case "list.dispatch": {
      const source = list()
      const pattern = items(input.pattern!).map(item => scalar(item) as boolean)
      if (pattern.length === 0) throw new Error("empty pattern")
      const picked = (keep: boolean) => listOf(source.filter((_, index) => pattern[index % pattern.length] === keep))
      return { truthy: picked(true), falsy: picked(false) }
    }
    case "list.crossReference": {
      const b = items(input.b!)
      const [first, second] = unzip(chunk(items(input.a!).flatMap(left => b.flatMap(right => [left, right])), 2))
      return { aOut: listOf(first ?? []), bOut: listOf(second ?? []) }
    }
    case "list.repeat": return { repeated: listOf(fill(Array<Json>(count(2)), input.value!)) }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

test("the list operator fixture agrees with lodash", () => {
  for (const row of fixture.cases as unknown as Case[]) {
    if (row.error === undefined) expect(run(row.operator, row.input), row.id).toEqual(row.output as Entry)
    else expect(() => run(row.operator, row.input), row.id).toThrow(row.error)
  }
})
