/** 🧮️ Recomputes the shared cases with third-party libraries and the JavaScript runtime, independent of the Rust operators. @see ../🧫️fixtures/🔣️.json */
import Ajv from "ajv"
import { expect, test } from "bun:test"
import convert from "color-convert"
import { color as parseColor, hsl, rgb } from "d3-color"
import { DateTime, Duration } from "luxon"
import { unit as mathUnit } from "mathjs"
import schema from "../../🧬️schema/🔣️.json"
import cases from "../🧫️fixtures/🔣️.json"

type Tagged = Record<string, unknown> & { $schema?: string }
type Inputs = Record<string, unknown>
type Span = { months: number; millis: number }

const DAY = 86_400_000
const refuse = (): never => {
  throw new RangeError("refused")
}
const tagged = (name: string, fields: Inputs = {}): Tagged => ({ $schema: name, ...fields })
const num = (value: number) => (Number.isFinite(value) ? tagged("number", { value: value === 0 ? 0 : value }) : refuse())
const txt = (value: string) => tagged("text", { value })
const flag = (value: boolean) => tagged("boolean", { value })
const atom = (value: unknown): unknown => (value !== null && typeof value === "object" ? (value as Tagged).value : value)
const schemaOf = (value: unknown): string => {
  if (value === null) return "empty"
  if (typeof value === "object") {
    const name = (value as Tagged).$schema ?? "dictionary"
    return name === "number" && Number.isInteger(atom(value)) ? "integer" : name
  }
  if (typeof value === "number") return Number.isInteger(value) ? "integer" : "number"
  return typeof value === "string" ? "text" : "boolean"
}

const numberIn = (input: Inputs, key: string, fallback: number): number => {
  const value = atom(input[key] ?? fallback)
  return typeof value === "number" ? value : refuse()
}
const textIn = (input: Inputs, key: string, fallback: string): string => {
  const value = atom(input[key] ?? fallback)
  return typeof value === "string" ? value : refuse()
}
const unitIn = (input: Inputs, key: string, fallback: number): number => {
  const value = numberIn(input, key, fallback)
  return value >= 0 && value <= 1 ? value : refuse()
}

type Rgba = [number, number, number, number]
const colorValue = ([red, green, blue, alpha]: Rgba) => tagged("color", { red, green, blue, alpha })
const colorIn = (input: Inputs, key: string, fallback: Rgba): Rgba => {
  const value = (input[key] ?? colorValue(fallback)) as Tagged
  return value.$schema === "color" ? [value.red as number, value.green as number, value.blue as number, value.alpha as number] : refuse()
}
const d3Rgb = ([red, green, blue, alpha]: Rgba) => rgb(red * 255, green * 255, blue * 255, alpha)
const fromD3 = (color: { r: number; g: number; b: number; opacity: number }): Rgba => [color.r / 255, color.g / 255, color.b / 255, color.opacity]
const hslOf = (color: Rgba) => {
  const value = hsl(d3Rgb(color))
  return { h: Number.isNaN(value.h) ? 0 : value.h, s: Number.isNaN(value.s) ? 0 : value.s, l: value.l }
}
const hexOf = (color: Rgba) => (color[3] === 1 ? d3Rgb(color).formatHex() : d3Rgb(color).formatHex8())
const luminance = ([red, green, blue]: Rgba) => convert.rgb.xyz.raw([red * 255, green * 255, blue * 255])[1] / 100

const DATE = /^(\d{4}-\d{2}-\d{2}|\d{8}|\d{4}-W\d{2}-\d|\d{4}W\d{3}|\d{4}-?\d{3})$/
const DATE_TIME = /^(\d{4}-\d{2}-\d{2}|\d{8}|\d{4}-W\d{2}-\d|\d{4}-\d{3})T([01]\d|2[0-3]):?[0-5]\d(:?[0-5]\d([.,]\d{1,3})?)?(Z|[+-]\d{2}(:?\d{2})?)?$/
const offsetIn = (value: string) => /(Z|[+-]\d{2}(:?\d{2})?)$/.exec(value.split("T")[1] ?? "")?.[0]
const calendar = (value: DateTime): DateTime => (value.isValid && value.year >= 0 && value.year <= 9999 ? value : refuse())

type Point = { time: DateTime; dated: boolean; local: boolean }
const parseDate = (raw: string): DateTime => (DATE.test(raw.trim()) ? calendar(DateTime.fromISO(raw.trim(), { zone: "utc" })) : refuse())
const parseDateTime = (raw: string): Point => {
  const written = raw.trim()
  if (!DATE_TIME.test(written)) return refuse()
  return { time: calendar(DateTime.fromISO(written, { zone: "utc", setZone: true })), dated: false, local: offsetIn(written) === undefined }
}
const offsetText = (time: DateTime, separator: string) => (time.offset === 0 ? "Z" : time.toFormat(separator ? "ZZ" : "ZZZ"))
const writeDate = (time: DateTime, style: string): string => {
  if (style === "calendar") return time.toFormat("yyyy-MM-dd")
  if (style === "basic") return time.toFormat("yyyyMMdd")
  if (style === "ordinal") return time.toFormat("yyyy-ooo")
  return style === "week" ? time.toISOWeekDate()! : refuse()
}
const writePoint = ({ time, dated, local }: Point, style = "calendar"): string => {
  if (dated) return writeDate(time, style)
  const separator = style === "basic" ? "" : ":"
  const clock = ["HH", "mm", "ss"].map(part => time.toFormat(part)).join(separator) + (time.millisecond ? `.${time.toFormat("SSS")}` : "")
  return `${writeDate(time, style)}T${clock}${local ? "" : offsetText(time, separator)}`
}
const dateValue = (time: DateTime) => tagged("date", { value: writeDate(calendar(time), "calendar") })
const dateTimeValue = (point: Point) => tagged("dateTime", { value: writePoint({ ...point, time: calendar(point.time) }) })
const pointIn = (input: Inputs, key: string): Point => {
  const value = (input[key] ?? tagged("date", { value: "1970-01-01" })) as Tagged
  if (value.$schema === "date") return { time: parseDate(value.value as string), dated: true, local: true }
  return value.$schema === "dateTime" ? parseDateTime(value.value as string) : refuse()
}

const spanOf = (parts: Record<string, number>): Span => {
  const months = (parts.years ?? 0) * 12 + (parts.months ?? 0)
  const exact = [parts.weeks, parts.days, parts.hours, parts.minutes, parts.seconds, parts.milliseconds].map(part => part ?? 0)
  if (exact.some(part => part > 0) && exact.some(part => part < 0)) return refuse()
  const millis = Duration.fromObject({ weeks: exact[0], days: exact[1], hours: exact[2], minutes: exact[3], seconds: exact[4], milliseconds: exact[5] }).as("milliseconds")
  if (Math.abs(millis - Math.round(millis)) > 1e-6 || months * millis < 0 || (parts.years ?? 0) * (parts.months ?? 0) < 0) return refuse()
  return { months, millis: Math.round(millis) }
}
const ISO_DURATION = /^[+-]?P(?!$)(\d+W|(\d+Y)?(\d+M)?(\d+D)?(T(?=\d)(\d+H)?(\d+M)?(\d+([.,]\d{1,3})?S)?)?)$/
const parseSpan = (raw: string): Span => {
  const written = raw.trim()
  if (!ISO_DURATION.test(written)) return refuse()
  return spanOf(Duration.fromISO(written.replace(/^\+/, "").replace(",", ".")).toObject() as Record<string, number>)
}
const exactParts = (millis: number) => Duration.fromMillis(Math.abs(millis)).shiftTo("days", "hours", "minutes", "seconds", "milliseconds")
const spanValue = ({ months, millis }: Span) => {
  const exact = exactParts(millis)
  const seconds = exact.seconds + exact.milliseconds / 1000
  const calendarPart = [[Math.trunc(Math.abs(months) / 12), "Y"], [Math.abs(months) % 12, "M"], [exact.days, "D"]].filter(([value]) => value).map(part => part.join("")).join("")
  const clock = [[exact.hours, "H"], [exact.minutes, "M"], [seconds, "S"]].filter(([value]) => value).map(part => part.join("")).join("")
  const written = !calendarPart && !clock ? "PT0S" : `${months < 0 || millis < 0 ? "-" : ""}P${calendarPart}${clock ? `T${clock}` : ""}`
  return tagged("duration", { value: written })
}
const spanIn = (input: Inputs, key: string, fallback: string): Span => {
  const value = (input[key] ?? tagged("duration", { value: fallback })) as Tagged
  return value.$schema === "duration" ? parseSpan(value.value as string) : refuse()
}

const scalar = (input: Inputs): unknown => {
  const value = input.value ?? 0
  return ["number", "integer", "text", "boolean"].includes(schemaOf(value)) ? atom(value) : refuse()
}
const toNumber = (value: unknown): number => {
  if (typeof value === "boolean") return Number(value)
  if (typeof value === "number") return value
  const written = (value as string).trim()
  if (!/^[+-]?\d+(\.\d+)?([eE][+-]?\d+)?$/.test(written)) return refuse()
  return Number.isFinite(Number(written)) ? Number(written) : refuse()
}
const ROUNDING: Record<string, (value: number) => number> = { refuse: Math.trunc, truncate: Math.trunc, floor: Math.floor, ceil: Math.ceil, round: value => Math.sign(value) * Math.round(Math.abs(value)) }

const UNITS: Record<string, [string, string]> = {
  mm: ["length", "mm"], m: ["length", "m"], km: ["length", "km"], mi: ["length", "mi"], ft: ["length", "ft"],
  m2: ["area", "m^2"], ft2: ["area", "ft^2"], l: ["volume", "l"], cm3: ["volume", "cm^3"], deg: ["angle", "deg"], rad: ["angle", "rad"],
  lb: ["mass", "lbm"], kg: ["mass", "kg"], h: ["time", "hour"], min: ["time", "minute"], C: ["temperature", "degC"], F: ["temperature", "degF"], K: ["temperature", "K"],
}
const ALIASES: Record<string, string> = { "m²": "m2", "°C": "C" }
const unitName = (symbol: string) => (UNITS[ALIASES[symbol] ?? symbol] ? (ALIASES[symbol] ?? symbol) : refuse())
const convertUnit = (value: number, from: string, to: string): number => {
  if (UNITS[from]![0] !== UNITS[to]![0]) return refuse()
  if (UNITS[from]![0] === "temperature" && mathUnit(value, UNITS[from]![1]).toNumber("K") < -1e-9) return refuse()
  return from === to ? value : mathUnit(value, UNITS[from]![1]).toNumber(UNITS[to]![1])
}
const quantityIn = (input: Inputs): [number, string] => {
  const value = (input.quantity ?? tagged("quantity", { value: 1, unit: "m" })) as Tagged
  return value.$schema === "quantity" ? [value.value as number, unitName(value.unit as string)] : refuse()
}
const quantityValue = (value: number, unit: string) => tagged("quantity", { value, unit })

const BLACK: Rgba = [0, 0, 0, 1]
const WHITE: Rgba = [1, 1, 1, 1]
const oracles: Record<string, (input: Inputs) => Inputs> = {
  number: input => ({ number: num(numberIn(input, "value", 0)) }),
  integer: input => {
    const value = numberIn(input, "value", 0)
    return { integer: num(Number.isInteger(value) ? value : refuse()) }
  },
  text: input => ({ text: txt(textIn(input, "value", "")) }),
  boolean: input => {
    const value = atom(input.value ?? false)
    return { boolean: flag(typeof value === "boolean" ? value : refuse()) }
  },
  image: input => ({ image: tagged("image", { dataUrl: textIn(input, "dataUrl", "") }) }),
  empty: () => ({ empty: tagged("empty") }),
  variable: input => {
    const name = input.name as string
    const payload = input[name] as Tagged
    if ((payload.$schema ?? input.schema) !== (input.schema ?? "dictionary")) return refuse()
    return { [name]: payload }
  },
  color: input => ({ color: colorValue([unitIn(input, "red", 0), unitIn(input, "green", 0), unitIn(input, "blue", 0), unitIn(input, "alpha", 1)]) }),
  colorFromHsl: input => {
    const value = hsl(numberIn(input, "hue", 0), unitIn(input, "saturation", 1), unitIn(input, "lightness", 0.5), unitIn(input, "alpha", 1))
    return { color: colorValue(fromD3(value.rgb())) }
  },
  colorFromHex: input => {
    const written = textIn(input, "hex", "#000000").trim()
    const parsed = parseColor(written.startsWith("#") ? written : `#${written}`)
    return { color: colorValue(parsed ? fromD3(parsed.rgb()) : refuse()) }
  },
  colorParts: input => {
    const value = colorIn(input, "color", BLACK)
    const { h, s, l } = hslOf(value)
    return { red: num(value[0]), green: num(value[1]), blue: num(value[2]), alpha: num(value[3]), hue: num(h), saturation: num(s), lightness: num(l), hex: txt(hexOf(value)) }
  },
  mixColor: input => {
    const first = colorIn(input, "first", BLACK)
    const second = colorIn(input, "second", WHITE)
    const weight = unitIn(input, "weight", 0.5)
    return { mixed: colorValue(first.map((part, index) => part * (1 - weight) + second[index]! * weight) as Rgba) }
  },
  lighten: input => {
    const value = colorIn(input, "color", BLACK)
    const amount = numberIn(input, "amount", 0.1)
    if (Math.abs(amount) > 1) return refuse()
    const { h, s, l } = hslOf(value)
    return { lightened: colorValue(fromD3(hsl(h, s, Math.min(1, Math.max(0, l + amount)), value[3]).rgb())) }
  },
  contrastRatio: input => {
    const front = colorIn(input, "foreground", BLACK)
    const back = colorIn(input, "background", WHITE)
    if (back[3] < 1) return refuse()
    const seen = front.map((part, index) => part * front[3] + back[index]! * (1 - front[3])) as Rgba
    const [low, high] = [luminance(seen), luminance(back)].sort((a, b) => a - b) as [number, number]
    return { ratio: num((high + 0.05) / (low + 0.05)) }
  },
  date: input => ({ date: dateValue(DateTime.fromObject({ year: numberIn(input, "year", 1970), month: numberIn(input, "month", 1), day: numberIn(input, "day", 1) }, { zone: "utc" })) }),
  dateTime: input => {
    const day = pointIn(input, "date").time
    const second = numberIn(input, "second", 0)
    const offset = textIn(input, "offset", "Z")
    if (!(second >= 0 && second < 60) || !/^(|Z|[+-]\d{2}:\d{2})$/.test(offset)) return refuse()
    const millis = Math.round(second * 1000)
    const time = DateTime.fromObject({ year: day.year, month: day.month, day: day.day, hour: numberIn(input, "hour", 0), minute: numberIn(input, "minute", 0), second: Math.trunc(millis / 1000), millisecond: millis % 1000 }, { zone: offset && offset !== "Z" ? `UTC${offset}` : "utc" })
    return { dateTime: dateTimeValue({ time, dated: false, local: offset === "" }) }
  },
  duration: input => {
    const parts = Object.fromEntries(["years", "months", "weeks", "days", "hours", "minutes", "seconds"].map(key => [key, numberIn(input, key, 0)]))
    return { duration: spanValue(spanOf(parts)) }
  },
  parseDate: input => ({ date: dateValue(parseDate(textIn(input, "text", "1970-01-01"))) }),
  parseDateTime: input => ({ dateTime: dateTimeValue(parseDateTime(textIn(input, "text", "1970-01-01T00:00:00Z"))) }),
  parseDuration: input => ({ duration: spanValue(parseSpan(textIn(input, "text", "PT0S"))) }),
  formatDate: input => ({ text: txt(writePoint(pointIn(input, "moment"), textIn(input, "style", "calendar"))) }),
  addDuration: input => {
    const start = pointIn(input, "start")
    const { months, millis } = spanIn(input, "amount", "P1D")
    if (start.dated && millis % DAY !== 0) return refuse()
    const moved = { ...start, time: calendar(start.time.plus({ months }).plus({ milliseconds: millis })) }
    return { end: start.dated ? dateValue(moved.time) : dateTimeValue(moved) }
  },
  dateDifference: input => {
    const from = pointIn(input, "from")
    const to = pointIn(input, "to")
    if (from.dated !== to.dated || from.local !== to.local) return refuse()
    const millis = to.time.toMillis() - from.time.toMillis()
    return { duration: spanValue({ months: 0, millis }), days: num(millis / DAY), seconds: num(millis / 1000) }
  },
  dateParts: input => {
    const { time } = pointIn(input, "moment")
    return { year: num(time.year), month: num(time.month), day: num(time.day), dayOfYear: num(time.ordinal) }
  },
  timeParts: input => {
    const value = (input.moment ?? tagged("dateTime", { value: "1970-01-01T00:00:00Z" })) as Tagged
    const { time, local } = value.$schema === "dateTime" ? parseDateTime(value.value as string) : refuse()
    return { hour: num(time.hour), minute: num(time.minute), second: num(time.second + time.millisecond / 1000), offset: local ? tagged("empty") : txt(offsetText(time, ":")) }
  },
  weekday: input => ({ weekday: num(pointIn(input, "moment").time.weekday) }),
  calendarWeek: input => {
    const { time } = pointIn(input, "moment")
    return { week: num(time.weekNumber), weekYear: num(time.weekYear) }
  },
  durationParts: input => {
    const { months, millis } = spanIn(input, "duration", "PT0S")
    const exact = exactParts(millis)
    const signed = (value: number, sign: number) => num(value * (sign < 0 ? -1 : 1))
    return { years: signed(Math.trunc(Math.abs(months) / 12), months), months: signed(Math.abs(months) % 12, months), days: signed(exact.days, millis), hours: signed(exact.hours, millis), minutes: signed(exact.minutes, millis), seconds: signed(exact.seconds + exact.milliseconds / 1000, millis) }
  },
  toNumber: input => ({ number: num(toNumber(scalar(input))) }),
  toInteger: input => {
    const rounding = textIn(input, "rounding", "refuse")
    const value = toNumber(scalar(input))
    const whole = (ROUNDING[rounding] ?? refuse)(value)
    if ((rounding === "refuse" && whole !== value) || Math.abs(whole) > Number.MAX_SAFE_INTEGER) return refuse()
    return { integer: num(whole) }
  },
  toBoolean: input => {
    const value = scalar(input)
    const written = typeof value === "string" ? value.trim().toLowerCase() : value
    if (written === "true" || written === "false") return { boolean: flag(written === "true") }
    return { boolean: flag(written === true || written === false ? written : written === 0 || written === 1 ? written === 1 : refuse()) }
  },
  toText: input => {
    const value = (input.value ?? 0) as Tagged
    const kind = schemaOf(value)
    if (kind === "color") return { text: txt(hexOf(colorIn(input, "value", BLACK))) }
    if (kind === "quantity") return { text: txt(`${String(value.value)} ${String(value.unit)}`) }
    return ["number", "integer", "text", "boolean", "date", "dateTime", "duration"].includes(kind) ? { text: txt(String(atom(value))) } : refuse()
  },
  typeOf: input => ({ type: txt(schemaOf(input.input === undefined ? tagged("empty") : input.input)) }),
  quantity: input => {
    const value = numberIn(input, "magnitude", 1)
    const unit = unitName(textIn(input, "unit", "m"))
    convertUnit(value, unit, unit)
    return { quantity: quantityValue(value, unit) }
  },
  convertUnit: input => {
    const [value, from] = quantityIn(input)
    const to = unitName(textIn(input, "unit", "mm"))
    const converted = convertUnit(value, from, to)
    return { converted: quantityValue(converted, to), magnitude: num(converted) }
  },
  quantityParts: input => {
    const [value, unit] = quantityIn(input)
    return { magnitude: num(value), unit: txt(unit) }
  },
}

const close = (actual: unknown, expected: unknown): boolean => {
  if (typeof actual === "number" && typeof expected === "number") return Math.abs(actual - expected) <= 1e-6 * Math.max(1, Math.abs(expected))
  if (actual === null || expected === null || typeof actual !== "object" || typeof expected !== "object") return actual === expected
  const keys = Object.keys(expected)
  return Object.keys(actual).length === keys.length && keys.every(key => close((actual as Inputs)[key], (expected as Inputs)[key]))
}

test("every shared case matches the independent computation", () => {
  const failures = (cases as { operator: string; input: Inputs; output?: Inputs; refusal?: string }[]).flatMap(({ operator, input, output, refusal }) => {
    const label = `${operator} ${JSON.stringify(input)}`
    try {
      const actual = oracles[operator.slice("primitive.".length)]!(input)
      return refusal === undefined && close(actual, output) ? [] : [`${label}: ${JSON.stringify(actual)}`]
    } catch (error) {
      return refusal === undefined ? [`${label}: ${String(error)}`] : []
    }
  })
  expect(failures).toEqual([])
})

test("every expected value follows the schema of the core values", () => {
  const validate = new Ajv({ strict: false }).compile(schema)
  const values = (cases as { operator: string; output?: Inputs }[]).flatMap(({ output }) => Object.values(output ?? {}))
  expect(values.filter(value => !validate(value))).toEqual([])
})
