import { expect, test } from "bun:test"
import { dsvFormat } from "d3-dsv"
import { capitalize, cloneDeep, get, has, isEqual, isPlainObject, mergeWith, omit, pick, set, unset, words } from "lodash"
import fixture from "../🧫️fixtures/🔣️.json"

type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
type Table = { [key: string]: Json }
type Row = { operator: string; input: Table; output?: Table; refusal?: string }

const rows = fixture as unknown as Row[]
const isTable = (value: Json): value is Table => isPlainObject(value)
const codePoints = (left: string, right: string): number => {
  const [a, b] = [Array.from(left), Array.from(right)]
  for (let index = 0; index < Math.min(a.length, b.length); index++) if (a[index] !== b[index]) return a[index].codePointAt(0)! - b[index].codePointAt(0)!
  return a.length - b.length
}
const keysOf = (table: Table): string[] => Object.keys(table).sort(codePoints)
const sorted = (value: Json): Json => (Array.isArray(value) ? value.map(sorted) : isTable(value) ? Object.fromEntries(keysOf(value).map((key) => [key, sorted(value[key])])) : value)
const names = (value: Json): string[] => (typeof value === "string" ? value.split(",").map((part) => part.trim()).filter(Boolean) : (value as string[]))
const split = (path: string): string[] => {
  const parts: string[] = []
  let part = ""
  for (let index = 0; index < path.length; index++) {
    if (path[index] === "\\") part += path[++index] === "0" ? "" : path[index]
    else if (path[index] === ".") (parts.push(part), (part = ""))
    else part += path[index]
  }
  return path === "" ? [] : [...parts, part]
}
const escaped = (key: string): string => (key === "" ? "\\0" : key.replaceAll("\\", "\\\\").replaceAll(".", "\\."))
const join = (path: string, key: string | number): string => (path === "" ? escaped(String(key)) : `${path}.${escaped(String(key))}`)
const read = (root: Json, path: string[]): Json | undefined => (path.length === 0 ? root : (get(root, path) as Json | undefined))

const walk = (value: Json, path: string, key: string | undefined, visit: (path: string, key: string | undefined, value: Json) => void): void => {
  visit(path, key, value)
  if (Array.isArray(value)) value.forEach((item, index) => walk(item, join(path, index), undefined, visit))
  else if (isTable(value)) keysOf(value).forEach((name) => walk(value[name], join(path, name), name, visit))
}

const natural = (left: string, right: string): number => {
  const chunks = (text: string) => text.match(/\d+|\D/gu) ?? []
  const [a, b] = [chunks(left), chunks(right)]
  for (let index = 0; index < Math.min(a.length, b.length); index++) {
    const numbers = /^\d/.test(a[index]) && /^\d/.test(b[index])
    const order = numbers ? Number(BigInt(a[index]) - BigInt(b[index])) : codePoints(a[index], b[index])
    if (order !== 0) return order
  }
  return a.length - b.length || codePoints(left, right)
}

const recased = (key: string, kind: string): string => {
  const parts = words(key, /\p{Lu}+(?=\p{Lu}\p{Ll}|\d|[^\p{L}\d]|$)|\p{Lu}?\p{Ll}+|\d+|\p{Lu}+/gu)
  const lower = parts.map((part) => part.toLowerCase())
  if (kind === "lower") return key.toLowerCase()
  if (kind === "upper") return key.toUpperCase()
  if (kind === "snake") return lower.join("_")
  if (kind === "kebab") return lower.join("-")
  if (kind === "pascal") return parts.map(capitalize).join("")
  if (kind === "camel") return parts.map((part, index) => (index === 0 ? part.toLowerCase() : capitalize(part))).join("")
  return key
}

const created = (root: Table, path: string[], value: Json): Table => {
  let node: any = root
  path.forEach((key, index) => {
    if (index === path.length - 1) set(node, [key], value)
    else node = node[key] ??= path[index + 1] === "0" ? [] : {}
  })
  return root
}

type Entry = { path: string; value?: Json; before?: Json; after?: Json }
const differences = (before: Json, after: Json) => {
  const found = { added: [] as Entry[], removed: [] as Entry[], changed: [] as Entry[] }
  const compare = (path: string, a: Json, b: Json) => {
    if (isTable(a) && isTable(b)) {
      for (const key of keysOf(a)) key in b ? compare(join(path, key), a[key], b[key]) : found.removed.push({ path: join(path, key), value: a[key] })
      for (const key of keysOf(b)) if (!(key in a)) found.added.push({ path: join(path, key), value: b[key] })
    } else if (Array.isArray(a) && Array.isArray(b)) {
      a.slice(0, b.length).forEach((item, index) => compare(join(path, index), item, b[index]))
      a.slice(b.length).forEach((value, index) => found.removed.push({ path: join(path, b.length + index), value }))
      b.slice(a.length).forEach((value, index) => found.added.push({ path: join(path, a.length + index), value }))
    } else if (!isEqual(a, b)) found.changed.push({ path, before: a, after: b })
  }
  compare("", before, after)
  return found
}

const oracles: Record<string, (input: any) => Table | undefined> = {
  pack: (input) => ({ dictionary: input }),
  unpack: ({ dictionary = {} }) => ({ dictionaryOut: dictionary }),
  get: ({ dictionary = {}, key = "" }) => ({ value: dictionary[key] }),
  set: ({ dictionary = {}, key = "", value = "" }) => ({ dictionaryOut: { ...dictionary, [key]: value } }),
  remove: ({ dictionary = {}, key = "" }) => ({ dictionaryOut: omit(dictionary, [key]) }),
  has: ({ dictionary = {}, key = "" }) => ({ exists: Object.hasOwn(dictionary, key) }),
  size: ({ dictionary = {} }) => ({ count: Object.keys(dictionary).length }),
  keys: ({ dictionary = {} }) => ({ keys: keysOf(dictionary).join(",") }),
  merge: ({ items = [] }) => ({ dictionary: Object.assign({}, ...items) }),
  create: ({ items = [] }) => ({ dictionary: Object.fromEntries(Array.from({ length: items.length / 2 }, (_, index) => [items[2 * index], items[2 * index + 1]])) }),
  fromLists: ({ names: keys = "", values = [] }) => ({ dictionary: Object.fromEntries(names(keys).map((key, index) => [key, values[index]])) }),
  fromPairs: ({ pairs = [] }) => ({ dictionary: Object.fromEntries(pairs.map((pair: any) => (Array.isArray(pair) ? pair : [pair.key, pair.value]))) }),
  values: ({ dictionary = {} }) => ({ values: keysOf(dictionary).map((key) => dictionary[key]) }),
  entries: ({ dictionary = {} }) => ({ entries: keysOf(dictionary).map((key) => ({ key, value: dictionary[key] })) }),
  getOr: ({ dictionary = {}, key = "", default: fallback = "" }) => ({ value: get(dictionary, [key], fallback) }),
  getPath: ({ dictionary = {}, path = "" }) => ({ value: read(dictionary, split(path))! }),
  hasPath: ({ dictionary = {}, path = "" }) => {
    const parts = split(path)
    return { exists: parts.length === 0 || (has(dictionary, parts) && !parts.some((part) => /^0\d/.test(part))) }
  },
  find: ({ dictionary = {}, query = "", within = "values", mode = "equals" }) => {
    const paths: string[] = []
    const matches = (value: Json) => (mode === "contains" ? typeof value === "string" && value.includes(query) : isEqual(value, query))
    walk(dictionary, "", undefined, (path, key, value) => {
      const byKey = within !== "values" && key !== undefined && (mode === "equals" ? key === query : key.includes(query))
      if (path !== "" && (byKey || (within !== "keys" && matches(value)))) paths.push(path)
    })
    return { paths, count: paths.length }
  },
  setPath: ({ dictionary = {}, path = "key", value = "" }) => ({ dictionaryOut: path === "" ? value : created(cloneDeep(dictionary), split(path), value) }),
  removePath: ({ dictionary = {}, path = "key" }) => {
    const copy = cloneDeep(dictionary)
    const parts = split(path)
    const parent = read(copy, parts.slice(0, -1))
    if (Array.isArray(parent)) parent.splice(Number(parts.at(-1)), 1)
    else unset(copy, parts)
    return { dictionaryOut: copy }
  },
  rename: ({ dictionary = {}, from = "", to = "" }) => ({ dictionaryOut: Object.fromEntries(Object.entries(dictionary).map(([key, value]) => [key === from ? to : key, value])) }),
  pick: ({ dictionary = {}, names: keys = "" }) => ({ dictionaryOut: pick(dictionary, names(keys)) }),
  omit: ({ dictionary = {}, names: keys = "" }) => ({ dictionaryOut: omit(dictionary, names(keys)) }),
  mergeDeep: ({ items = [] }) => ({ dictionary: mergeWith({}, ...cloneDeep(items), (_: Json, source: Json) => (Array.isArray(source) ? source : undefined)) }),
  sortKeys: ({ dictionary = {}, order = "natural", ignoreCase = false }) => {
    const folded = (key: string) => (ignoreCase ? key.toLowerCase() : key)
    const compare = order.startsWith("natural") ? natural : codePoints
    const keys = Object.keys(dictionary).sort((a, b) => compare(folded(a), folded(b)) || codePoints(a, b))
    if (order.endsWith("escending")) keys.reverse()
    return { keys, values: keys.map((key) => dictionary[key]) }
  },
  mapKeys: ({ dictionary = {}, prefix = "", suffix = "", case: kind = "keep" }) => ({ dictionaryOut: Object.fromEntries(Object.entries(dictionary).map(([key, value]) => [`${prefix}${recased(key, kind)}${suffix}`, value])) }),
  equal: ({ left = {}, right = {} }) => ({ equal: isEqual(left, right) }),
  difference: ({ before = {}, after = {} }) => {
    const found = differences(before, after)
    return { difference: found as unknown as Json, added: found.added.map((entry) => entry.path), removed: found.removed.map((entry) => entry.path), changed: found.changed.map((entry) => entry.path) }
  },
  toTable: ({ rows: input = [] }) => {
    const columns = [...new Set<string>(input.flatMap(Object.keys))].sort(codePoints)
    return { table: Object.fromEntries(columns.map((column) => [column, input.map((row: Table) => row[column] ?? null)])), columns }
  },
  fromTable: ({ table = {} }) => {
    const length = (Object.values(table)[0] as Json[] | undefined)?.length ?? 0
    return { rows: Array.from({ length }, (_, index) => Object.fromEntries(Object.entries(table).map(([name, column]) => [name, (column as Json[])[index]]))) }
  },
  column: ({ rows: input = [], column = "" }) => ({ values: input.map((row: Table) => row[column] ?? null) }),
  whereEquals: ({ rows: input = [], column = "", value = "" }) => {
    const matches = input.filter((row: Table) => column in row && isEqual(row[column], value))
    return { matches, count: matches.length }
  },
  joinBy: ({ left = [], right = [], column = "id", mode = "inner" }) => ({
    rows: left.flatMap((row: Table) => {
      const found = right.filter((other: Table) => row[column] != null && isEqual(row[column], other[column]))
      return found.length ? found.map((other: Table) => ({ ...row, ...other })) : mode === "left" ? [row] : []
    }),
  }),
  toJson: ({ dictionary = {}, indented = false }) => ({ json: JSON.stringify(sorted(dictionary), null, indented ? 2 : 0) }),
  fromJson: ({ json = "{}" }) => ({ parsed: JSON.parse(json) }),
}

test("the JavaScript runtime and lodash agree with every dictionary row", () => {
  let checked = 0
  for (const row of rows) {
    if (row.output === undefined || !(row.operator in oracles)) continue
    expect({ row: row.input, result: oracles[row.operator](cloneDeep(row.input)) }).toEqual({ row: row.input, result: row.output })
    checked++
  }
  const special = ["applyDifference", "toCsv", "fromCsv"]
  expect(checked).toBe(rows.filter((row) => row.output !== undefined && !special.includes(row.operator)).length)
})

test("applying a difference restores the other side", () => {
  for (const row of rows.filter((row) => row.operator === "applyDifference" && row.output)) {
    const { dictionary = {}, difference = {} } = row.input as { dictionary?: Table; difference?: Table }
    expect(differences(dictionary, row.output!.dictionaryOut)).toEqual({ added: [], removed: [], changed: [], ...difference } as never)
  }
})

const cell = (value: Json, comma: boolean): string => (value === null || value === undefined ? "" : typeof value === "number" && comma ? String(value).replace(".", ",") : String(value))

test("d3-dsv reads the written CSV back into the cells", () => {
  for (const row of rows.filter((row) => row.operator === "toCsv" && row.output)) {
    const { rows: input = [], columns, separator = ",", decimalComma = false, header = true } = row.input as Record<string, any>
    const order: string[] = columns ?? [...new Set<string>(input.flatMap(Object.keys))].sort(codePoints)
    const expected = [...(header && order.length ? [order] : []), ...input.map((entry: Table) => order.map((name) => cell(entry[name], decimalComma)))]
    expect(dsvFormat(separator).parseRows(row.output!.csv as string)).toEqual(expected)
  }
})

test("d3-dsv splits the read CSV into the same fields", () => {
  for (const row of rows.filter((row) => row.operator === "fromCsv" && row.output)) {
    const { csv = "", separator = ",", decimalComma = false, header = true } = row.input as Record<string, any>
    const parsed = dsvFormat(separator === "\\t" ? "\t" : separator).parseRows(csv)
    const columns = row.output!.columns as string[]
    if (header && parsed.length) expect(parsed.shift()).toEqual(columns)
    const output = row.output!.rows as Table[]
    expect(parsed.length).toBe(output.length)
    parsed.forEach((fields, line) =>
      fields.forEach((field, index) => {
        const value = output[line][columns[index]]
        if (typeof value === "number") expect(Number(decimalComma ? field.replace(",", ".") : field)).toBe(value)
        else expect(field).toBe(cell(value, false))
      }),
    )
  }
})

test("every refusal row of the JSON reader is refused by the runtime too", () => {
  for (const row of rows.filter((row) => row.operator === "fromJson" && row.refusal)) {
    const text = row.input.json as string
    const duplicate = /"a":1,"a"/.test(text)
    if (!duplicate) expect(() => JSON.parse(text)).toThrow()
  }
})
