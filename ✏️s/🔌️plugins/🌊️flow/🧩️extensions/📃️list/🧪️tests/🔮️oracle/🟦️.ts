/** 🔮️ Computes the shared List cases with lodash and the JavaScript runtime as an independent check of the Rust operators. */
import { expect, test } from "bun:test"
import lodash from "lodash"
import fixture from "../🧫️fixtures/🔣️.json"

type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
type Inputs = Record<string, Json>
type Case = { operator: string; input: Inputs; output?: Record<string, Json>; error?: string }

const MAXIMUM_ITEMS = 65_536
const MAXIMUM_WINDOWED = 1_000_000

function fail(message: string): never {
  throw new Error(message)
}

const kind = (value: Json): string => (Array.isArray(value) ? "list" : value === null ? "null" : typeof value === "object" ? "dictionary" : typeof value === "string" ? "text" : typeof value)

function homogeneous(items: Json[]): Json[] {
  const kinds = lodash.uniq(items.filter((item) => item !== null).map(kind))
  if (kinds.length > 1) fail(`list mixes schema ${kinds.join(" and ")}`)
  return items
}

function added(kept: Json[], item: Json, result: Json[]): Json[] {
  if (kept.length) homogeneous([kept[0], item])
  return result
}

function list(input: Inputs, key: string): Json[] {
  if (!(key in input)) fail(`missing input: ${key}`)
  const value = input[key]
  if (!Array.isArray(value)) fail(`${key} expects a list`)
  return homogeneous(value)
}

function integer(input: Inputs, key: string, fallback: number): number {
  const value = key in input ? input[key] : fallback
  if (typeof value !== "number") fail(`${key} expects a number`)
  if (!Number.isInteger(value)) fail(`${key} expects a whole number`)
  return value
}

function atLeast(input: Inputs, key: string, fallback: number, minimum: number): number {
  const value = integer(input, key, fallback)
  if (value < minimum) fail(minimum === 0 ? `${key} must not be negative` : `${key} must be at least ${minimum}`)
  return value
}

const bounded = (count: number, maximum = MAXIMUM_ITEMS): number => (count > maximum ? fail(`the result would have more than ${maximum} items`) : count)

function flag(input: Inputs, key: string): boolean {
  const value = key in input ? input[key] : false
  return typeof value === "boolean" ? value : fail(`${key} expects a boolean`)
}

function booleans(input: Inputs, key: string): boolean[] {
  return list(input, key).map((value) => (typeof value === "boolean" ? value : fail(`${key} expects booleans`)))
}

function pattern(input: Inputs, key: string, fallback: boolean[]): boolean[] {
  if (!(key in input)) return fallback
  const values = booleans(input, key)
  return values.length ? values : fail(`${key} is empty`)
}

const value = (input: Inputs): Json => ("value" in input ? input.value : 0)
const same = (left: Json, right: Json): boolean => lodash.isEqual(left, right)
const inner = (item: Json): Json[] => (Array.isArray(item) ? item : fail("every item has to be a list"))
const slots = (input: Inputs, key: string): Json[] => lodash.sortBy(Object.entries((input[key] ?? {}) as Record<string, Json>), ([slot]) => Number(slot)).map(([, item]) => item)
const cut = (size: number, at: number): number => (at >= 0 ? Math.min(at, size) : Math.max(size + at, 0))
const present = (items: Json[]): Json[] => (items.length ? items : fail("the list is empty"))

function position(input: Inputs, items: Json[], inclusive = 0): number {
  const index = integer(input, "index", 0)
  return index >= 0 && index < items.length + inclusive ? index : fail("index out of range")
}

const ordinal = (key: Json): Json => (kind(key) === "dictionary" && (key as Record<string, Json>).$schema === "date" ? (key as Record<string, Json>).value : key)

function order(input: Inputs, items: Json[], sortKeys: Json[]): Json[] {
  const keys = sortKeys.map(ordinal)
  if (keys.some((key) => !["number", "text", "boolean"].includes(kind(key)))) fail("only numbers, texts and booleans can be ordered")
  const direction = flag(input, "descending") ? -1 : 1
  const compare = (left: Json, right: Json): number => (typeof left === "string" ? Buffer.compare(Buffer.from(left), Buffer.from(right as string)) : Number(left) - Number(right))
  return items
    .map((item, index) => ({ item, key: keys[index] }))
    .sort((left, right) => direction * compare(left.key, right.key))
    .map(({ item }) => item)
}

function keysOf(input: Inputs, items: Json[]): Json[] {
  const name = (input.key ?? "") as string
  if (name) return items.map((item) => (kind(item) === "dictionary" && name in (item as Record<string, Json>) ? (item as Record<string, Json>)[name] : fail(`an item has no key ${name}`)))
  if (!("keys" in input)) fail("connect keys or name a key")
  const keys = list(input, "keys")
  return keys.length === items.length ? keys : fail("keys and list have different lengths")
}

function mixed(items: Json[], seed: number): Json[] {
  const result = [...items]
  let state = BigInt.asUintN(64, BigInt(seed))
  for (let index = result.length - 1; index > 0; index--) {
    state = BigInt.asUintN(64, state + 0x9e3779b97f4a7c15n)
    let draw = BigInt.asUintN(64, (state ^ (state >> 30n)) * 0xbf58476d1ce4e5b9n)
    draw = BigInt.asUintN(64, (draw ^ (draw >> 27n)) * 0x94d049bb133111ebn)
    const other = Number((draw ^ (draw >> 31n)) % BigInt(index + 1))
    ;[result[index], result[other]] = [result[other], result[index]]
  }
  return result
}

function sequence(input: Inputs, fallback: number): number[] {
  const start = (input.start ?? 0) as number
  const step = (input.step ?? 1) as number
  return lodash.times(bounded(atLeast(input, "count", fallback, 0)), (index) => start + step * index)
}

const operators: Record<string, (input: Inputs) => Record<string, Json>> = {
  empty: () => ({ list: [] }),
  pack: (input) => ({ list: homogeneous("*" in input ? [input["*"]] : lodash.sortBy(Object.entries(input), ([name]) => name).map(([, item]) => item)) }),
  range: (input) => ({ range: sequence(input, 1) }),
  series: (input) => ({ series: sequence(input, 10) }),
  repeat: (input) => ({ repeated: lodash.times(bounded(atLeast(input, "count", 3, 0)), () => value(input)) }),
  create: (input) => ({ created: homogeneous(slots(input, "items")) }),
  cross: (input) => {
    const [left, right] = [list(input, "list"), list(input, "other")]
    bounded(left.length * right.length)
    return { left: left.flatMap((item) => right.map(() => item)), right: left.flatMap(() => right) }
  },
  get: (input) => {
    const items = list(input, "list")
    const [index, count, wrap] = [integer(input, "index", 0), integer(input, "count", 1), flag(input, "wrap")]
    if (count < 1 || count > 1024) fail("count is not between 1 and 1024")
    present(items)
    return Object.fromEntries(
      lodash.times(count, (offset) => {
        const at = wrap ? (((index % items.length) + items.length) % items.length + offset) % items.length : index + offset
        return [String(offset), at >= 0 && at < items.length ? items[at] : fail("index out of range")]
      }),
    )
  },
  size: (input) => ({ count: lodash.size(list(input, "list")) }),
  first: (input) => ({ item: lodash.head(present(list(input, "list")))! }),
  last: (input) => ({ item: lodash.last(present(list(input, "list")))! }),
  slice: (input) => {
    const items = list(input, "list")
    const fromEnd = (index: number) => (index < 0 ? index + items.length : index)
    const low = Math.max(fromEnd(integer(input, "start", 0)), 0)
    const high = Math.min(fromEnd(integer(input, "end", -1)), items.length - 1)
    return { sliced: high < low ? [] : items.slice(low, high + 1) }
  },
  take: (input) => {
    const [items, count] = [list(input, "list"), integer(input, "count", 1)]
    return { taken: count >= 0 ? lodash.take(items, count) : lodash.takeRight(items, -count) }
  },
  drop: (input) => {
    const [items, count] = [list(input, "list"), integer(input, "count", 1)]
    return { rest: count >= 0 ? lodash.drop(items, count) : lodash.dropRight(items, -count) }
  },
  everyNth: (input) => {
    const items = list(input, "list")
    const [step, offset] = [atLeast(input, "step", 2, 1), atLeast(input, "offset", 0, 0)]
    return { picked: items.filter((_, index) => index >= offset && (index - offset) % step === 0) }
  },
  split: (input) => {
    const items = list(input, "list")
    const at = cut(items.length, integer(input, "index", 1))
    return { head: items.slice(0, at), tail: items.slice(at) }
  },
  chunk: (input) => {
    const items = list(input, "list")
    return { chunks: lodash.chunk(items, atLeast(input, "size", 2, 1)) }
  },
  window: (input) => {
    const items = list(input, "list")
    const [size, step] = [atLeast(input, "size", 2, 1), atLeast(input, "step", 1, 1)]
    bounded(Math.max(Math.floor((items.length - size) / step) + 1, 0) * size, MAXIMUM_WINDOWED)
    return { windows: lodash.range(0, items.length - size + 1, step).map((start) => items.slice(start, start + size)) }
  },
  set: (input) => {
    const items = list(input, "list")
    const index = position(input, items)
    const item = value(input)
    return { listOut: added(items.filter((_, at) => at !== index), item, items.map((kept, at) => (at === index ? item : kept))) }
  },
  append: (input) => {
    const items = list(input, "list")
    return { listOut: homogeneous([...items, value(input)]) }
  },
  insert: (input) => {
    const items = list(input, "list")
    const index = position(input, items, 1)
    const item = value(input)
    return { listOut: added(items, item, [...items.slice(0, index), item, ...items.slice(index)]) }
  },
  remove: (input) => {
    const items = list(input, "list")
    const index = position(input, items)
    return { listOut: items.filter((_, at) => at !== index) }
  },
  concatenate: (input) => ({ joined: homogeneous(lodash.flatten(slots(input, "lists") as Json[][])) }),
  flatten: (input) => {
    const items = list(input, "list")
    return { flattened: homogeneous((flag(input, "deep") ? lodash.flattenDeep(items) : lodash.flatten(items)) as Json[]) }
  },
  reverse: (input) => ({ reversed: lodash.reverse([...list(input, "list")]) }),
  rotate: (input) => {
    const [items, amount] = [list(input, "list"), integer(input, "amount", 1)]
    const by = items.length ? ((amount % items.length) + items.length) % items.length : 0
    return { rotated: [...items.slice(by), ...items.slice(0, by)] }
  },
  cycle: (input) => {
    const items = list(input, "list")
    const count = bounded(atLeast(input, "count", 10, 0))
    if (count) present(items)
    return { cycled: lodash.times(count, (index) => items[index % items.length]) }
  },
  shuffle: (input) => {
    const items = list(input, "list")
    const shuffled = mixed(items, integer(input, "seed", 1))
    expect(lodash.sortBy(shuffled)).toEqual(lodash.sortBy(items))
    return { shuffled }
  },
  replaceAll: (input) => {
    const items = list(input, "list")
    const [wanted, replacement] = [value(input), input.replacement]
    const kept = items.filter((item) => !same(item, wanted))
    const result = items.map((item) => (same(item, wanted) ? replacement : item))
    return { replaced: kept.length < items.length ? added(kept, replacement, result) : result }
  },
  transpose: (input) => {
    const rows = list(input, "list").map(inner)
    if (rows.some((row) => row.length !== rows[0].length)) fail("the rows have different lengths")
    return { transposed: rows.length ? (lodash.zip(...rows) as Json[][]) : [] }
  },
  interleave: (input) => {
    const lists = slots(input, "lists").map(inner)
    return { interleaved: homogeneous(lodash.zip(...lists).flat().filter((item) => item !== undefined) as Json[]) }
  },
  weave: (input) => {
    const [left, right] = [[...list(input, "list")], [...list(input, "other")]]
    const selectors = pattern(input, "pattern", [false, true])
    const woven: Json[] = []
    for (let at = 0; (selectors.includes(false) && left.length) || (selectors.includes(true) && right.length); at++) {
      const source = selectors[at % selectors.length] ? right : left
      if (source.length) woven.push(source.shift()!)
    }
    return { woven: homogeneous(woven) }
  },
  cull: (input) => {
    const items = list(input, "list")
    const mask = pattern(input, "mask", [true, false])
    return { kept: items.filter((_, index) => mask[index % mask.length]) }
  },
  partition: (input) => {
    const [items, mask] = [list(input, "list"), booleans(input, "mask")]
    if (items.length !== mask.length) fail("mask and list have different lengths")
    const [matched, unmatched] = lodash.partition(lodash.zip(items, mask), ([, keep]) => keep)
    return { matched: matched.map(([item]) => item!), unmatched: unmatched.map(([item]) => item!) }
  },
  dispatch: (input) => {
    const items = list(input, "list")
    const selectors = pattern(input, "pattern", [true, false])
    return { listA: items.filter((_, index) => selectors[index % selectors.length]), listB: items.filter((_, index) => !selectors[index % selectors.length]) }
  },
  unique: (input) => ({ distinct: lodash.uniqWith(list(input, "list"), same) }),
  union: (input) => ({ united: homogeneous(lodash.unionWith(list(input, "list"), list(input, "other"), same)) }),
  intersection: (input) => ({ common: lodash.intersectionWith(lodash.uniqWith(list(input, "list"), same), list(input, "other"), same) }),
  difference: (input) => ({ remaining: lodash.differenceWith(lodash.uniqWith(list(input, "list"), same), list(input, "other"), same) }),
  indexOf: (input) => ({ position: lodash.findIndex(list(input, "list"), (item) => same(item, value(input))) }),
  indicesOf: (input) => {
    const items = list(input, "list")
    return { positions: lodash.range(items.length).filter((index) => same(items[index], value(input))) }
  },
  contains: (input) => ({ found: list(input, "list").some((item) => same(item, value(input))) }),
  countOf: (input) => ({ occurrences: list(input, "list").filter((item) => same(item, value(input))).length }),
  sort: (input) => {
    const items = list(input, "list")
    return { sorted: order(input, items, items) }
  },
  sortBy: (input) => {
    const items = list(input, "list")
    return { sorted: order(input, items, keysOf(input, items)) }
  },
  groupBy: (input) => {
    const items = list(input, "list")
    const names = keysOf(input, items).map(String)
    if (names.includes("$schema")) fail("a group cannot be named $schema")
    const groups = lodash.groupBy(lodash.zip(items, names), ([, name]) => name)
    return { groups: lodash.mapValues(groups, (members) => members.map(([item]) => item!)), names: lodash.uniq(names) }
  },
  zip: (input) => {
    const [left, right] = [list(input, "list"), list(input, "other")]
    return { zipped: lodash.zip(left, right).slice(0, Math.min(left.length, right.length)) as Json[][] }
  },
  unzip: (input) => {
    const pairs = list(input, "list").map((item) => (inner(item).length === 2 ? inner(item) : fail("every item has to be a pair")))
    return { firsts: pairs.map(([first]) => first), seconds: pairs.map(([, second]) => second) }
  },
}

const cases = fixture as unknown as Case[]

test("every operator of the catalogue has an oracle", () => {
  expect(lodash.uniq(cases.map((row) => row.operator)).sort()).toEqual(Object.keys(operators).map((name) => `list.${name}`).sort())
})

test.each(cases.map((row) => [row.operator, JSON.stringify(row.input), row] as const))("%s %s", (_, __, row) => {
  const run = () => operators[row.operator.slice("list.".length)](row.input)
  if (row.error !== undefined) expect(run).toThrow(row.error)
  else expect(run()).toEqual(row.output!)
})
