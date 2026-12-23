import { expect, test } from "bun:test"
import { create, all } from "mathjs"
import { ImprovedNoise } from "three/examples/jsm/math/ImprovedNoise.js"
import fixture from "../🧫️fixtures/🔣️.json"
import translations from "../../🌐️translations/🔣️.json"

type Item = Record<string, unknown>
type Case = { operator: string; kind: string; input: Item; output?: Item; error?: string; partial?: boolean }

const math = create(all, {})
const big = (value: number) => math.bignumber(value)
const bigs = (values: number[]) => values.map(big)
const between = (value: number, from: number, to: number) => math.divide(math.subtract(big(value), big(from)), math.subtract(big(to), big(from)))
const along = (from: number, to: number, t: ReturnType<typeof between>) => math.add(big(from), math.multiply(math.subtract(big(to), big(from)), t))
const cases = fixture.cases as unknown as Case[]

const number = (value: unknown) => ({ $schema: "number", value: value as number })
const boolean = (value: boolean) => ({ $schema: "boolean", value })
const structured = (schema: string, [x, y, z]: number[]) => ({ $schema: schema, x, y, z })
const domain = (from: number, to: number) => ({ $schema: "domain", from, to })
const list = (items: unknown[]) => Object.fromEntries([["$schema", "list"], ...items.map((item, index) => [String(index), item])])
const items = (value: unknown): Item[] =>
  Object.entries(value as Record<string, Item>)
    .filter(([key]) => /^\d+$/.test(key))
    .sort(([left], [right]) => Number(left) - Number(right))
    .map(([, item]) => item)
const scalar = (value: unknown) => (value as { value: number }).value
const numbers = (value: unknown) => items(value).map(scalar)
const components = (value: unknown) => {
  const { x, y, z } = value as { x: number; y: number; z: number }
  return [x, y, z]
}
const schemaOf = (value: unknown) => (value as { $schema: string }).$schema
const bounds = (value: unknown) => value as { from: number; to: number }
const real = (value: unknown) => Number(value)

const MASK = (1n << 64n) - 1n
const GOLDEN = 0x9e3779b97f4a7c15n
function splitmix(seed: bigint): bigint {
  let stage = BigInt.asUintN(64, seed + GOLDEN)
  stage = BigInt.asUintN(64, (stage ^ (stage >> 30n)) * 0xbf58476d1ce4e5b9n)
  stage = BigInt.asUintN(64, (stage ^ (stage >> 27n)) * 0x94d049bb133111ebn)
  return stage ^ (stage >> 31n)
}
function state(seed: number): bigint {
  const bytes = new DataView(new ArrayBuffer(8))
  bytes.setFloat64(0, seed + 0)
  return splitmix(bytes.getBigUint64(0))
}
const element = (from: bigint, index: number) => splitmix((from + BigInt(index) * GOLDEN) & MASK)

function noise(seed: number, x: number, y: number, z: number): number {
  const perlin = new ImprovedNoise()
  if (seed === 0) return perlin.noise(x, y, z)
  const table = Array.from({ length: 256 }, (_, index) => index)
  const from = state(seed)
  for (let index = 255; index > 0; index--) {
    const other = Number((element(from, index) * BigInt(index + 1)) >> 64n)
    ;[table[index], table[other]] = [table[other], table[index]]
  }
  const at = (index: number) => table[index & 255]
  const [cx, cy, cz] = [x, y, z].map(value => Math.floor(value) & 255)
  const [rx, ry, rz] = [x, y, z].map(value => value - Math.floor(value))
  const fade = (t: number) => t * t * t * (t * (t * 6 - 15) + 10)
  const mix = (a: number, b: number, t: number) => a + t * (b - a)
  const corner = (dx: number, dy: number, dz: number) => {
    const hash = at(at(at(cx + dx) + cy + dy) + cz + dz) & 15
    const [px, py, pz] = [rx - dx, ry - dy, rz - dz]
    const u = hash < 8 ? px : py
    const v = hash < 4 ? py : hash === 12 || hash === 14 ? px : pz
    return (hash & 1 ? -u : u) + (hash & 2 ? -v : v)
  }
  const [u, v, w] = [rx, ry, rz].map(fade)
  const plane = (dz: number) => mix(mix(corner(0, 0, dz), corner(1, 0, dz), u), mix(corner(0, 1, dz), corner(1, 1, dz), u), v)
  return mix(plane(0), plane(1), w)
}

const formulas = create(all, {})
formulas.import(
  {
    ln: (x: number) => Math.log(x),
    log: (x: number, base = 10) => Number(math.log(x, base).toFixed(12)),
    root: (x: number, degree: number) => Math.sign(x) * Math.pow(Math.abs(x), 1 / degree),
    clamp: (x: number, low: number, high: number) => Math.min(Math.max(x, low), high),
    lerp: (from: number, to: number, t: number) => from + (to - from) * t,
    snap: (x: number, step: number) => math.number(math.multiply(math.sign(big(x)), math.multiply(math.floor(math.add(math.abs(math.divide(big(x), big(step))), 0.5)), big(step))) as ReturnType<typeof big>),
    smoothStep: (x: number, low: number, high: number) => {
      const t = Math.min(Math.max((x - low) / (high - low), 0), 1)
      return t * t * (3 - 2 * t)
    },
  },
  { override: true },
)

function output({ operator, input }: Case): Item {
  const name = operator.slice("math.".length)
  const n = (key: string) => scalar(input[key])
  const one = (key: string, value: unknown) => ({ [key]: number(real(value)) })
  const unary = (key: string, operation: (x: number) => unknown) => one(key, operation(n("number")))
  const pair = (operation: "add" | "subtract", key: string) => {
    const { a, b } = input
    if (schemaOf(a) === "number") return one(key, math[operation](n("a"), n("b")))
    return { [key]: structured(schemaOf(a), math[operation](components(a), components(b)) as number[]) }
  }
  const values = () => numbers(input.list)
  const vector = (key: string) => components(input[key])
  const unit = (value: number[]) => bigs(value).map(component => real(math.divide(component, math.norm(bigs(value)))))
  const sample = () => ((input.sample as { value: boolean }).value ? "unbiased" : "uncorrected")

  switch (name) {
    case "add": return pair("add", "sum")
    case "subtract": return pair("subtract", "difference")
    case "addVariadic": {
      const terms = items({ ...(input.items as Item) })
      if (schemaOf(terms[0]) === "number") return one("sum", math.sum(terms.map(scalar)))
      return { sum: structured(schemaOf(terms[0]), terms.map(components).reduce((total, term) => math.add(total, term) as number[])) }
    }
    case "multiply": return one("product", math.multiply(n("a"), n("b")))
    case "divide": return one("quotient", math.divide(n("a"), n("b")))
    case "power": return one("power", math.pow(n("a"), n("b")))
    case "modulo": return one("modulo", n("a") - Math.trunc(n("a") / n("b")) * n("b"))
    case "negate": return unary("negated", x => math.unaryMinus(x))
    case "abs": return unary("absolute", x => math.abs(x))
    case "sqrt": return unary("root", x => math.sqrt(x))
    case "min": return one("minimum", math.min(n("a"), n("b")))
    case "max": return one("maximum", math.max(n("a"), n("b")))
    case "floor": return unary("floor", x => math.floor(x))
    case "ceil": return unary("ceiling", x => math.ceil(x))
    case "round": return unary("rounded", x => Math.sign(x) * math.floor(Math.abs(x) + 0.5))
    case "sin": return unary("sine", x => math.sin(x))
    case "cos": return unary("cosine", x => math.cos(x))
    case "tan": return unary("tangent", x => math.tan(x))
    case "passThrough": return unary("numberOut", x => x)
    case "remap": return one("remapped", n("toMin") + ((n("value") - n("fromMin")) / (n("fromMax") - n("fromMin"))) * (n("toMax") - n("toMin")))
    case "random": return one("random", n("min") + (n("max") - n("min")) * (Number(state(n("seed"))) / 2 ** 64))
    case "sum": return one("sum", values().reduce((total, value) => total + value, 0))
    case "move": {
      const kind = schemaOf(input.subject)
      return { [kind]: structured(kind, math.add(vector("subject"), vector("offset")) as number[]), [kind === "point" ? "vector" : "point"]: null }
    }
    case "asin": return unary("angle", x => math.asin(x))
    case "acos": return unary("angle", x => math.acos(x))
    case "atan": return unary("angle", x => math.atan(x))
    case "atan2": return one("angle", math.atan2(n("y"), n("x")))
    case "sinh": return unary("sine", x => math.sinh(x))
    case "cosh": return unary("cosine", x => math.cosh(x))
    case "tanh": return unary("tangent", x => math.tanh(x))
    case "degrees": return unary("degrees", x => math.unit(x, "rad").toNumber("deg"))
    case "radians": return unary("radians", x => math.unit(x, "deg").toNumber("rad"))
    case "exp": return unary("exponential", x => math.exp(x))
    case "ln": return unary("logarithm", x => math.log(x))
    case "log": return one("logarithm", Number(math.log(n("number"), n("base")).toString()))
    case "root": return one("root", math.nthRoot(n("number"), n("degree")))
    case "sign": return unary("sign", x => math.sign(x))
    case "truncate": return unary("truncated", x => math.fix(x))
    case "fraction": return unary("fraction", x => x - math.fix(x))
    case "factorial": return unary("factorial", x => math.factorial(x))
    case "clamp": return one("clamped", math.min(math.max(n("value"), n("low")), n("high")))
    case "lerp": return one("interpolated", n("from") + (n("to") - n("from")) * n("t"))
    case "smoothStep": return one("smoothed", formulas.evaluate("smoothStep(value, low, high)", { value: n("value"), low: n("low"), high: n("high") }))
    case "greatestCommonDivisor": return one("divisor", math.gcd(n("a"), n("b")))
    case "leastCommonMultiple": return one("multiple", math.lcm(n("a"), n("b")))
    case "pi": return one("pi", math.pi)
    case "tau": return one("tau", math.tau)
    case "e": return one("e", math.e)
    case "expression": {
      const scope = Object.fromEntries(
        Object.entries(input.variables as Record<string, Item>).map(([slot, value]) => [/^\d+$/.test(slot) ? String.fromCharCode(97 + Number(slot)) : slot, scalar(value)]),
      )
      return one("result", formulas.evaluate((input.formula as { value: string }).value, scope))
    }
    case "vector.components": {
      const [x, y, z] = vector("vector")
      return { x: number(x), y: number(y), z: number(z) }
    }
    case "vector.scale": return { scaled: structured(schemaOf(input.vector), math.multiply(vector("vector"), n("factor")) as number[]) }
    case "vector.dot": return one("dot", math.dot(vector("a"), vector("b")))
    case "vector.cross": return { cross: structured("vector", math.cross(vector("a"), vector("b")) as number[]) }
    case "vector.length": return one("length", Math.hypot(...vector("vector")))
    case "vector.normalize": return { normalized: structured("vector", unit(vector("vector"))) }
    case "vector.distance": return one("distance", math.distance(vector("a"), vector("b")))
    case "vector.angle": return one("angle", Math.acos(math.dot(unit(vector("a")), unit(vector("b")))))
    case "vector.lerp": return { interpolated: structured(schemaOf(input.a), math.add(math.multiply(vector("a"), 1 - n("t")), math.multiply(vector("b"), n("t"))) as number[]) }
    case "vector.rotate": {
      const turned = math.rotate(vector("vector"), n("angle"), vector("axis")) as unknown as number[] | { toArray(): number[] }
      return { rotated: structured(schemaOf(input.vector), Array.isArray(turned) ? turned : turned.toArray()) }
    }
    case "mean": return one("mean", math.mean(values()))
    case "median": return one("median", math.median(values()))
    case "variance": return one("variance", math.variance(values(), sample()))
    case "standardDeviation": return one("deviation", math.std(values(), sample()))
    case "minimumOf": return one("minimum", math.min(values()))
    case "maximumOf": return one("maximum", math.max(values()))
    case "product": return one("product", values().length ? math.prod(values()) : 1)
    case "cumulativeSum": return { sums: list(values().length ? (math.cumsum(values()) as number[]).map(number) : []) }
    case "histogram": {
      let low = Math.min(...values())
      let high = Math.max(...values())
      if (low === high) [low, high] = [low - 0.5, high + 0.5]
      const bins = n("bins")
      const edges = Array.from({ length: bins + 1 }, (_, bin) => low + ((high - low) * bin) / bins)
      const counts = edges.slice(1).map((end, bin) => values().filter(value => value >= edges[bin] && (value < end || (bin === bins - 1 && value <= end))).length)
      return { counts: list(counts.map(number)), edges: list(edges.map(number)) }
    }
    case "randomList": {
      const from = state(n("seed"))
      const draws = Array.from({ length: n("count") }, (_, index) => Number(element(from, index) >> 11n) / 2 ** 53)
      return { numbers: list(draws.map(unit => number(n("min") * (1 - unit) + n("max") * unit))) }
    }
    case "randomInteger": return one("integer", BigInt(n("min")) + ((state(n("seed")) * BigInt(n("max") - n("min") + 1)) >> 64n))
    case "noise": return one("noise", noise(n("seed"), n("x"), n("y"), n("z")))
    case "domainDivide": {
      const { from, to } = bounds(input.domain)
      const points = Array.from({ length: n("count") + 1 }, (_, index) => from + ((to - from) * index) / n("count"))
      return { parts: list(points.slice(1).map((end, index) => domain(points[index], end))), values: list(points.map(number)) }
    }
    case "domainRemap": {
      const source = bounds(input.source)
      const target = bounds(input.target)
      return one("mapped", target.from + ((n("value") - source.from) / (source.to - source.from)) * (target.to - target.from))
    }
    case "includes": {
      const { from, to } = bounds(input.domain)
      return { included: boolean(n("value") >= Math.min(from, to) && n("value") <= Math.max(from, to)) }
    }
    case "point": return { pointOut: structured("point", [n("x"), n("y"), n("z")]) }
    case "vector": return { vectorOut: structured("vector", [n("x"), n("y"), n("z")]) }
    case "domain": return { domainOut: domain(n("from"), n("to")) }
    default: throw new Error(`No independent oracle for ${operator}`)
  }
}

function assertClose(actual: unknown, expected: unknown, context: string): void {
  if (typeof expected === "number") {
    expect(typeof actual, context).toBe("number")
    expect(Math.abs((actual as number) - expected), `${context}: ${actual} differs from ${expected}`).toBeLessThanOrEqual(1e-9 * Math.max(Math.abs(expected), 1))
  } else if (expected && typeof expected === "object") {
    expect(Object.keys(actual as Item).sort(), context).toEqual(Object.keys(expected).sort())
    for (const [key, value] of Object.entries(expected)) assertClose((actual as Item)[key], value, context)
  } else {
    expect(actual, context).toEqual(expected)
  }
}

test("every successful Math case agrees with mathjs, three and the JavaScript runtime", () => {
  for (const row of cases) {
    if (row.output) assertClose(output(row), row.output, `${row.operator} ${JSON.stringify(row.input)}`)
  }
})

test("every Math operator has a case and two languages", () => {
  const covered = new Set(cases.map(row => row.operator))
  for (const [id, entry] of Object.entries(translations)) {
    expect(covered.has(id), `${id} has no case`).toBe(true)
    for (const text of [entry.name, entry.summary, ...Object.values(entry.channels)]) {
      expect(text.en.length && text.de.length, id).toBeGreaterThan(0)
    }
  }
})
