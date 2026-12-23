/** 🔮️ Independent check of the shared text cases with the JavaScript runtime: `Intl.Segmenter`, `RegExp`, `Intl.NumberFormat`, URI and Base64 codecs. */
import { expect, test } from "bun:test"
import fixture from "./🧫️fixtures/🔣️.json"

type Input = Record<string, any>
type Case = { operator: string; input: Input; output?: Input; refusal?: string }

const segmenter = new Intl.Segmenter("und", { granularity: "grapheme" })
const clusters = (text: string): string[] => [...segmenter.segment(text)].map((part) => part.segment)
const fold = (text: string): string => text.toUpperCase().toLowerCase()

/** 🔎️ Character indices at which the needle covers whole characters. */
function positions(text: string, needle: string): number[] {
  const parts = clusters(text)
  const found: number[] = []
  for (let start = 0; start < parts.length; start += 1) {
    let covered = ""
    let end = start
    while (end < parts.length && covered.length < needle.length) covered += parts[end++]
    if (covered === needle) {
      found.push(start)
      start = end - 1
    }
  }
  return found
}

/** 🧵️ The pattern in the runtime's syntax: letters and digits of every script count as word characters. */
const expression = (input: Input, global: boolean): RegExp => new RegExp((input.pattern as string).replaceAll("\\w", "[\\p{L}\\p{N}_]"), `u${global ? "g" : ""}${input.flags ?? ""}`)
const clusterIndex = (text: string, offset: number): number => clusters(text.slice(0, offset)).length
const words = /[\p{L}\p{N}\p{M}]+(?:['’-][\p{L}\p{N}\p{M}]+)*/gu

/** 🔢️ A number as `Intl.NumberFormat` writes it for the locale of the input. */
function written(value: number, locale: string, decimals: number | undefined, grouping: boolean): string {
  const digits = decimals === undefined || decimals < 0 ? { maximumFractionDigits: 20 } : { minimumFractionDigits: decimals, maximumFractionDigits: decimals }
  const format = new Intl.NumberFormat(locale || "en", { ...digits, useGrouping: grouping ? "auto" : false, signDisplay: "negative" })
  return format.format(value)
}

function formatted(input: Input): string {
  const values = input.values === undefined ? {} : typeof input.values === "object" ? input.values : { value: input.values }
  let positional = 0
  return (input.template as string).replace(/\{\{|\}\}|\{([^{}:]*)(?::([^{}]*))?\}/g, (match, name: string, spec = "") => {
    if (match === "{{") return "{"
    if (match === "}}") return "}"
    const key = name || String(positional++)
    const value = key.split(".").reduce((current: any, part) => current[part], values)
    const [, fill, align, sign, zero, width, group, precision, percent] = /^(?:(.)?([<>^]))?(\+)?(0)?(\d+)?(,)?(?:\.(\d+))?(%)?$/u.exec(spec)!
    let body = String(value)
    let prefix = ""
    if (typeof value === "number") {
      body = written(percent ? value * 100 : value, input.locale ?? "", precision === undefined ? undefined : Number(precision), group !== undefined) + (percent ? "%" : "")
      if (body.startsWith("-")) [prefix, body] = ["-", body.slice(1)]
      else if (sign) prefix = "+"
    }
    const missing = Math.max(0, Number(width ?? 0) - prefix.length - clusters(body).length)
    const filled = (count: number) => (fill ?? (zero ? "0" : " ")).repeat(count)
    if (zero && !align) return prefix + filled(missing) + body
    const side = align ?? (typeof value === "number" ? ">" : "<")
    if (side === "<") return prefix + body + filled(missing)
    if (side === "^") return filled(Math.floor(missing / 2)) + prefix + body + filled(missing - Math.floor(missing / 2))
    return filled(missing) + prefix + body
  })
}

function parsed(input: Input): number {
  const parts = new Intl.NumberFormat(input.locale || "en").formatToParts(12345.6)
  const group = input.locale ? parts.find((part) => part.type === "group")!.value : ""
  const decimal = parts.find((part) => part.type === "decimal")!.value
  return Number((input.text as string).trim().split(group || "\u0000").join("").replace(decimal, "."))
}

const oracle: Record<string, (input: Input) => Input> = {
  concat: ({ a, b }) => ({ text: a + b }),
  upper: ({ text }) => ({ textOut: text.toUpperCase() }),
  lower: ({ text }) => ({ textOut: text.toLowerCase() }),
  capitalize: ({ text, words: every }) => ({ textOut: text.replace(every ? /(?<![\p{L}\p{N}'’])\p{L}/gu : /\p{L}/u, (letter: string) => letter.toUpperCase()) }),
  trim: ({ text, side }) => ({ textOut: side === "start" ? text.trimStart() : side === "end" ? text.trimEnd() : text.trim() }),
  pad: ({ text, length = 8, fill = " ", side = "start" }) => {
    const missing = Math.max(0, length - clusters(text).length)
    const before = side === "start" ? missing : side === "end" ? 0 : Math.floor(missing / 2)
    const filled = (count: number) => Array.from({ length: count }, (_, index) => clusters(fill)[index % clusters(fill).length]).join("")
    return { textOut: filled(before) + text + filled(missing - before) }
  },
  repeat: ({ text, count = 2 }) => ({ textOut: text.repeat(count) }),
  reverse: ({ text }) => ({ textOut: clusters(text).reverse().join("") }),
  replace: ({ text, search, replacement = "", all = true }) => {
    const parts = clusters(text)
    const found = positions(text, search)
    for (const at of (all ? found : found.slice(0, 1)).reverse()) parts.splice(at, clusters(search).length, replacement)
    return { textOut: parts.join("") }
  },
  insert: ({ text, index = 0, insertion = "" }) => ({ textOut: clusters(text).toSpliced(index, 0, insertion).join("") }),
  remove: ({ text, start = 0, count = 1 }) => ({ textOut: clusters(text).toSpliced(start, count).join("") }),
  slice: ({ text, start = 0, end }) => ({ textOut: clusters(text).slice(start, end).join("") }),
  split: ({ text, separator = "," }) => ({ parts: text.split(separator) }),
  lines: ({ text }) => ({ lines: text === "" ? [] : text.replace(/(\r\n|\n|\r)$/, "").split(/\r\n|\n|\r/) }),
  characters: ({ text }) => ({ characters: clusters(text) }),
  words: ({ text }) => ({ words: text.match(words) ?? [] }),
  join: ({ list, separator = ", " }) => ({ text: list.join(separator) }),
  format: (input) => ({ text: formatted(input) }),
  length: ({ text }) => ({ length: clusters(text).length }),
  isBlank: ({ text }) => ({ blank: /^\s*$/u.test(text) }),
  contains: ({ text, search, ignoreCase }) => ({ found: search === "" || positions(ignoreCase ? fold(text) : text, ignoreCase ? fold(search) : search).length > 0 }),
  startsWith: ({ text, search, ignoreCase }) => ({ starts: search === "" || positions(ignoreCase ? fold(text) : text, ignoreCase ? fold(search) : search)[0] === 0 }),
  endsWith: ({ text, search, ignoreCase }) => {
    const [whole, end] = ignoreCase ? [fold(text), fold(search)] : [text, search]
    return { ends: end === "" || clusters(whole).slice(-clusters(end).length).join("") === end }
  },
  indexOf: ({ text, search, from = 0 }) => ({ index: search === "" ? Math.min(from, clusters(text).length) : (positions(text, search).find((at) => at >= from) ?? -1) }),
  count: ({ text, search }) => ({ count: positions(text, search).length }),
  compare: ({ a, b, ignoreCase }) => {
    const [left, right] = ignoreCase ? [fold(a), fold(b)] : [a, b]
    const order = Buffer.compare(Buffer.from(left), Buffer.from(right))
    return { order: Math.sign(order), equal: order === 0 }
  },
  matchPattern: (input) => {
    const match = expression(input, false).exec(input.text)
    const named = Object.fromEntries(Object.entries(match?.groups ?? {}).map(([name, value]) => [name, value ?? ""]))
    return { matched: match !== null, match: match?.[0] ?? "", start: match ? clusterIndex(input.text, match.index) : -1, groups: match?.slice(1).map((group) => group ?? "") ?? [], named }
  },
  findAll: (input) => {
    const matches = [...input.text.matchAll(expression(input, true))] as RegExpExecArray[]
    return { count: matches.length, matches: matches.map((match) => match[0]), starts: matches.map((match) => clusterIndex(input.text, match.index)), groups: matches.map((match) => match.slice(1).map((group) => group ?? "")) }
  },
  replacePattern: (input) => {
    const all = input.all ?? true
    const count = all ? [...input.text.matchAll(expression(input, true))].length : Number(expression(input, false).test(input.text))
    return { textOut: input.text.replace(expression(input, all), input.replacement ?? ""), count }
  },
  splitPattern: (input) => ({ parts: input.text.split(expression(input, false)) }),
  parseNumber: (input) => ({ number: parsed(input) }),
  parseBoolean: ({ text }) => ({ boolean: ["true", "yes", "ja", "wahr", "1"].includes(text.trim().toLowerCase()) }),
  fromNumber: ({ number, decimals, grouping = false, locale = "" }) => ({ text: written(number, locale, decimals, grouping) }),
  codePoints: ({ text }) => ({ codes: Array.from(text as string, (character) => character.codePointAt(0)) }),
  fromCodePoints: ({ codes }) => ({ text: String.fromCodePoint(...codes) }),
  encodeUri: ({ text }) => ({ textOut: encodeURIComponent(text) }),
  decodeUri: ({ text }) => ({ textOut: decodeURIComponent(text) }),
  encodeBase64: ({ text }) => ({ textOut: Buffer.from(text, "utf8").toString("base64") }),
  decodeBase64: ({ text }) => ({ textOut: Buffer.from(text, "base64").toString("utf8") }),
}

test("the JavaScript runtime computes every shared text result", () => {
  for (const { operator, input, output } of fixture.cases as Case[]) {
    if (output === undefined) continue
    expect({ operator, input, output: oracle[operator.slice("text.".length)]!(input) }).toEqual({ operator, input, output })
  }
})
