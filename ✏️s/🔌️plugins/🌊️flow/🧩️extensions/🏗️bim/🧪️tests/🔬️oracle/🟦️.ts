/** 🔮️ Independent reference of the shared bim cases: geometry through polygon-clipping and d3-polygon, ids through BigInt.
 * @see ../🧫️fixtures/🔣️.json */
import { expect, test } from "bun:test"
import { polygonArea } from "d3-polygon"
import clipping from "polygon-clipping"
import fixture from "../🧫️fixtures/🔣️.json"
import translations from "../../🌐️translations/🔣️.json"

type Value = null | boolean | number | string | { [key: string]: Value }
type Record_ = { [key: string]: Value }
type Case = { name: string; operator: string; input?: Record_; steps?: (Case & { as: string })[]; expect?: Record_; refusal?: string }
type Box = [number, number, number, number]

class Refusal extends Error {}
const refuse = (message: string): never => {
  throw new Refusal(message)
}

const record = (schema: string, fields: Record_ = {}): Record_ => ({ $schema: schema, ...fields })
const list = (items: Value[]): Record_ => record("list", Object.fromEntries(items.map((item, index) => [String(index), item])))
const number = (value: number) => record("number", { value })
const text = (value: string) => record("text", { value })
const boolean = (value: boolean) => record("boolean", { value })
const kind = (value: Value): string => (value && typeof value === "object" ? String(value.$schema ?? "") : "")
const items = (value: Value | undefined): Record_[] =>
  value && typeof value === "object"
    ? Object.keys(value)
        .filter((key) => key !== "$schema")
        .sort((a, b) => Number(a) - Number(b))
        .map((key) => value[key] as Record_)
    : []
const flat = (values: Record_[]): Record_[] => values.flatMap((value) => (kind(value) === "list" ? flat(items(value)) : [value]))

function canonical(value: Value): string {
  if (value === null) return "z"
  if (typeof value === "boolean") return value ? "b1" : "b0"
  if (typeof value === "number") {
    const view = new DataView(new ArrayBuffer(8))
    view.setFloat64(0, value + 0)
    return "n" + view.getBigUint64(0).toString(16).padStart(16, "0")
  }
  if (typeof value === "string") return `s${Buffer.byteLength(value)}:${value}`
  const keys = Object.keys(value).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))
  return `{${keys.map((key) => canonical(key) + canonical(value[key])).join("")}}`
}

function derivedId(content: Record_): string {
  let hash = 0xcbf29ce484222325n
  for (const byte of Buffer.from(canonical(content))) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n)
  return `${kind(content)}-${hash.toString(16).padStart(16, "0")}`
}

const idOf = (element: Record_) => String(element.id || derivedId(element))
const identify = (element: Record_, name: string, id = ""): Record_ => {
  const named = { ...element, name }
  return { ...named, id: id || derivedId(named) }
}

const OPENINGS = ["window", "door", "opening"]
const ELEMENTS = ["material", "space", "wall", "slab", "column", "window", "beam", "door", "opening", "roof", "stair", "railing", "curtainWall", "foundation", "furniture"]
const MODELS = ["site", "building", "story", ...ELEMENTS.slice(1)]
const ANY = [...ELEMENTS, "site", "building", "story", "zone", "group"]
const PARTS = [...ELEMENTS.slice(1), "group", "zone"]
const CHILD_KEYS = ["buildings", "stories", "slab", "elements", "spaces", "hosted"]

const childrenOf = (node: Record_): Record_[] =>
  CHILD_KEYS.flatMap((key) => (node[key] === undefined ? [] : kind(node[key]) === "list" ? items(node[key]) : [node[key] as Record_])).filter((child) => kind(child) !== "")

type Visit = { node: Record_; parent: number; depth: number }
function walk(root: Record_): Visit[] {
  const visits: Visit[] = []
  const visit = (node: Record_, parent: number, depth: number) => {
    const index = visits.push({ node, parent, depth }) - 1
    for (const child of childrenOf(node)) visit(child, index, depth + 1)
  }
  visit(root, -1, 0)
  return visits
}

const rectangle = ([u0, v0, u1, v1]: Box): [number, number][] => [
  [u0, v0],
  [u1, v0],
  [u1, v1],
  [u0, v1],
]
const size = (shape: ReturnType<typeof clipping.union>) =>
  shape.reduce((total, polygon) => total + polygon.reduce((sum, ring, index) => sum + (index ? -1 : 1) * Math.abs(polygonArea(ring as [number, number][])), 0), 0)
const boxArea = (box: Box) => (box[2] > box[0] && box[3] > box[1] ? Math.abs(polygonArea(rectangle(box))) : 0)
const shared = (a: Box, b: Box) => size(clipping.intersection([rectangle(a)], [rectangle(b)]))
const n = (element: Record_, key: string) => Number(element[key] ?? 0)
const opening = (element: Record_): Box => [n(element, "offset"), n(element, "sill"), n(element, "offset") + n(element, "width"), n(element, "sill") + n(element, "height")]
const shown = (value: number) => String(Math.round(value * 1000) / 1000 + 0)

function face(element: Record_): [number, number] | undefined {
  switch (kind(element)) {
    case "wall":
    case "curtainWall":
      return [n(element, "length"), n(element, "height")]
    case "slab":
    case "foundation":
      return [n(element, "width"), n(element, "depth")]
    case "roof":
      return [n(element, "width") + 2 * n(element, "overhang"), n(element, "depth") + 2 * n(element, "overhang")]
    case "window":
    case "door":
    case "opening":
      return [n(element, "width"), n(element, "height")]
  }
}

const slope = (element: Record_) => (kind(element) === "roof" && element.shape !== "flat" ? 1 / Math.cos((n(element, "pitch") * Math.PI) / 180) : 1)

function grossArea(element: Record_): number | undefined {
  if (kind(element) === "space") return n(element, "area")
  const extent = face(element)
  return extent && boxArea([0, 0, ...extent]) * slope(element)
}

function netArea(element: Record_): number | undefined {
  const gross = grossArea(element)
  const holes = items(element.hosted).filter((child) => OPENINGS.includes(kind(child)))
  if (gross === undefined || !holes.length) return gross
  return gross - holes.reduce((total, hole) => total + boxArea(opening(hole)), 0) * slope(element)
}

function volume(element: Record_, area: (element: Record_) => number | undefined): number | undefined {
  switch (kind(element)) {
    case "wall":
    case "slab":
    case "roof":
    case "foundation":
    case "curtainWall": {
      const face = area(element)
      return face === undefined ? undefined : face * n(element, "thickness")
    }
    case "column":
      return n(element, "width") * n(element, "depth") * n(element, "height")
    case "beam":
      return n(element, "length") * n(element, "width") * n(element, "depth")
    case "space":
      return n(element, "area") * n(element, "height")
  }
}

function outside(hole: Record_, host: Record_): string | undefined {
  const extent = face(host)
  if (!extent) return
  const box = opening(hole)
  if (size(clipping.difference([rectangle(box)], [rectangle([0, 0, ...extent])])) <= 1e-9) return
  const along = box[0] < 0 || box[2] > extent[0]
  const lead = `${kind(hole)} does not fit in ${kind(host)}: it spans`
  return along ? `${lead} ${shown(box[0])} to ${shown(box[2])} m along a length of ${shown(extent[0])} m` : `${lead} ${shown(box[1])} to ${shown(box[3])} m across a height of ${shown(extent[1])} m`
}

class Arguments {
  constructor(
    readonly input: Record_,
    readonly defaults: Record_,
  ) {}
  get(key: string): Value | undefined {
    return this.input[key] ?? this.defaults[key]
  }
  scalar(key: string): Value {
    const value = this.get(key)
    if (value === undefined) return refuse(`${key} is missing`)
    return value && typeof value === "object" ? (value.value ?? refuse(`${key} expects a single value`)) : value
  }
  number(key: string): number {
    const value = this.scalar(key)
    return typeof value === "number" ? value : refuse(`${key} expects a finite number`)
  }
  positive(key: string): number {
    const value = this.number(key)
    return value > 0 ? value : refuse(`${key} must be greater than zero`)
  }
  nonNegative(key: string): number {
    const value = this.number(key)
    return value >= 0 ? value : refuse(`${key} must not be negative`)
  }
  text(key: string): string {
    const value = this.scalar(key)
    return typeof value === "string" ? value : refuse(`${key} expects a text`)
  }
  choice(key: string, options: string[]): string {
    const value = this.text(key)
    return options.includes(value) ? value : refuse(`${key} must be one of ${options.join(", ")}`)
  }
  element(key: string, kinds: string[]): Record_ {
    const value = this.get(key)
    if (value === undefined) return refuse(`${key} is missing`)
    return kinds.includes(kind(value)) ? (value as Record_) : refuse(`${key} expects ${kinds.join(" or ")}`)
  }
  elements(key: string, kinds: string[]): Record_[] {
    const values = flat(items(this.get(key)))
    return values.every((value) => kinds.includes(kind(value))) ? values : refuse(`${key} expects ${kinds.join(" or ")}`)
  }
  numbers(key: string, fallback: number[]): number[] {
    if (this.input[key] === undefined) return fallback
    return items(this.input[key]).map((item) => Number(item.value ?? item))
  }
}

const DEFAULTS: Record<string, Record_> = {
  material: { name: "Concrete", density: 2400, conductivity: 1.4, strength: 30, specificHeat: 1000, category: "Concrete" },
  space: { name: "Space", area: 20, height: 2.8, x: 0, y: 0, width: 0, number: "", usage: "" },
  wall: { length: 4, height: 2.8, thickness: 0.2 },
  slab: { width: 10, depth: 8, thickness: 0.25 },
  column: { width: 0.4, depth: 0.4, height: 3 },
  window: { width: 1.2, height: 1.4, sill: 0.9, offset: 0.5 },
  beam: { length: 4, width: 0.3, depth: 0.5, z: 3 },
  door: { width: 0.9, height: 2.1, offset: 0.5, leaves: "Single" },
  opening: { width: 1, height: 1, sill: 0, offset: 0.5 },
  roof: { width: 10, depth: 8, thickness: 0.3, shape: "gable", pitch: 30, overhang: 0.5, z: 3 },
  stair: { width: 1.2, rise: 3, maxRiser: 0.19, tread: 0.28 },
  railing: { length: 4, height: 1.1, postSpacing: 1.2 },
  curtainWall: { length: 6, height: 3, thickness: 0.1, uSpacing: 1.5, vSpacing: 3 },
  foundation: { width: 1.5, depth: 1.5, thickness: 0.5, z: -0.5 },
  furniture: { typeName: "Chair", width: 0.5, depth: 0.5, height: 0.9 },
}

const SIZES: Record<string, string[]> = {
  wall: ["length", "height", "thickness"],
  slab: ["width", "depth", "thickness"],
  column: ["width", "depth", "height"],
  window: ["width", "height"],
  beam: ["length", "width", "depth"],
  door: ["width", "height"],
  opening: ["width", "height"],
  roof: ["width", "depth", "thickness"],
  stair: ["width", "rise", "maxRiser", "tread"],
  railing: ["length", "height", "postSpacing"],
  curtainWall: ["length", "height", "thickness", "uSpacing", "vSpacing"],
  foundation: ["width", "depth", "thickness"],
  furniture: ["width", "depth", "height"],
}

function element(type: string, input: Record_): Record_ {
  const hosted = ["window", "door", "opening"].includes(type)
  const args = new Arguments(input, { x: 0, y: 0, angle: 0, name: "", id: "", ...DEFAULTS[type] })
  if (type === "material") {
    const fields = { density: args.positive("density"), conductivity: args.nonNegative("conductivity"), strength: args.nonNegative("strength"), specificHeat: args.nonNegative("specificHeat"), category: args.choice("category", ["Concrete", "Masonry", "Wood", "Metal", "Glass", "Insulation", "Finish", "Membrane", "Other"]) }
    return identify(record(type, fields), args.text("name") || refuse("name of a material must not be empty"))
  }
  if (type === "space") {
    const fields = { area: args.positive("area"), height: args.positive("height"), x: args.number("x"), y: args.number("y"), width: args.nonNegative("width"), number: args.text("number"), usage: args.text("usage") }
    return identify(record(type, fields), args.text("name"), args.text("id"))
  }
  const fields: Record_ = {}
  if (type === "roof") {
    fields.shape = args.choice("shape", ["flat", "gable", "hip"])
    const pitch = args.nonNegative("pitch")
    if (pitch >= 89) refuse("pitch must be below 89 degrees")
    fields.pitch = fields.shape === "flat" ? 0 : pitch
    fields.overhang = args.nonNegative("overhang")
  }
  if (type === "furniture") fields.typeName = args.text("typeName") || refuse("typeName must not be empty")
  for (const key of SIZES[type]) fields[key] = args.positive(key)
  if (hosted) {
    fields.offset = args.nonNegative("offset")
    fields.sill = type === "door" ? 0 : args.nonNegative("sill")
  } else {
    for (const key of ["x", "y", "angle"]) fields[key] = args.number(key)
    if (["beam", "roof", "foundation"].includes(type)) fields.z = args.number("z")
  }
  if (type === "door") fields.leaves = args.choice("leaves", ["Single", "Double"])
  if (type === "roof") {
    const span = { flat: 0, gable: n(fields, "depth") + 2 * n(fields, "overhang"), hip: Math.min(n(fields, "width"), n(fields, "depth")) + 2 * n(fields, "overhang") }[fields.shape as "flat"]
    fields.rise = (span / 2) * Math.tan((n(input.pitch as Record_ ?? number(30), "value") * Math.PI) / 180)
  }
  if (type === "stair") {
    const risers = Math.max(1, Math.ceil(n(fields, "rise") / n(fields, "maxRiser") - 1e-9))
    Object.assign(fields, { risers, riser: n(fields, "rise") / risers, going: (risers - 1) * n(fields, "tread") })
  }
  if (type === "railing") fields.posts = Math.max(1, Math.ceil(n(fields, "length") / n(fields, "postSpacing") - 1e-9)) + 1
  if (type === "curtainWall") fields.panels = Math.max(1, Math.ceil(n(fields, "length") / n(fields, "uSpacing") - 1e-9)) * Math.max(1, Math.ceil(n(fields, "height") / n(fields, "vSpacing") - 1e-9))
  if (input.material) fields.material = args.element("material", ["material"])
  return identify(record(type, fields), args.text("name"), args.text("id"))
}

const SCHEMAS: Record<string, { fields: string[]; defaults: Record_ }> = {
  material: { fields: ["name", "density", "conductivity", "strength"], defaults: { density: 2400, conductivity: 1.4, strength: 30 } },
  space: { fields: ["name", "area", "height"], defaults: { area: 20, height: 2.8 } },
  wall: { fields: ["length", "height", "thickness"], defaults: { length: 4, height: 2.8, thickness: 0.2 } },
  slab: { fields: ["width", "depth", "thickness"], defaults: { width: 10, depth: 8, thickness: 0.25 } },
  column: { fields: ["width", "depth", "height"], defaults: { width: 0.4, depth: 0.4, height: 3 } },
  window: { fields: ["width", "height", "sill"], defaults: { width: 1.2, height: 1.4, sill: 0.9 } },
  story: { fields: ["elevation", "height", "elements", "spaces"], defaults: { elevation: 0, height: 3 } },
  building: { fields: ["name", "stories"], defaults: {} },
}

function component(type: string, input: Record_): Record_ {
  const { fields, defaults } = SCHEMAS[type]
  const given: Record_ = Object.fromEntries(fields.filter((key) => input[key] !== undefined).map((key) => [key, kind(input[key]) === "list" || !kind(input[key]) ? input[key] : (input[key] as Record_).value]))
  const instance = input[type] ? { ...(input[type] as Record_), ...given } : record(type, { ...defaults, ...given })
  if ((!input[type] && !Object.keys(given).length) || fields.some((key) => instance[key] === undefined)) return { [`${type}Out`]: null, errors: list([text("incomplete")]) }
  const channel = (value: Value) => (typeof value === "number" ? number(value) : typeof value === "string" ? text(value) : value)
  return { [`${type}Out`]: instance, errors: list([]), ...Object.fromEntries(fields.map((key) => [`${key}Out`, channel(instance[key])])) }
}

const story = (name: string, elevation: number, height: number, parts: Record_[], level?: number): Record_ => ({
  ...identify(record("story", { elevation, height, ...(level === undefined ? {} : { level }) }), name),
  elements: list(parts.filter((part) => kind(part) !== "space")),
  spaces: list(parts.filter((part) => kind(part) === "space")),
})

function floor(node: Record_) {
  const parts = walk(node).map((visit) => visit.node)
  const of = (type: string) => parts.filter((part) => kind(part) === type)
  const sum = (values: number[]) => values.reduce((a, b) => a + b, 0)
  const spaces = sum(of("space").map((part) => n(part, "area")))
  const solids = sum(of("wall").map((part) => n(part, "length") * n(part, "thickness"))) + sum(of("column").map((part) => n(part, "width") * n(part, "depth")))
  const gross = of("slab").length ? sum(of("slab").map((part) => boxArea([0, 0, n(part, "width"), n(part, "depth")]))) : spaces + solids
  return { story: node, gross, enclosed: of("slab").length ? gross : spaces, net: of("space").length ? spaces : Math.max(gross - solids, 0) }
}

function place(args: Arguments): Record_ {
  const host = args.element("host", ["wall", "slab", "roof", "curtainWall", "column", "beam", "foundation", "space", "furniture", "stair"])
  const child = { ...args.element("element", ELEMENTS.slice(1)) }
  const [along, across, up] = ["along", "across", "up"].map((key) => args.number(key))
  const type = kind(child)
  if (OPENINGS.includes(type)) {
    const allowed = type === "door" ? ["wall", "curtainWall"] : type === "window" ? ["wall", "curtainWall", "roof"] : ["wall", "curtainWall", "roof", "slab"]
    if (!allowed.includes(kind(host))) refuse(`${type} cannot be placed in ${kind(host)}`)
    child.offset = n(child, "offset") + along
    child.sill = n(child, "sill") + (["wall", "curtainWall"].includes(kind(host)) ? up : across)
  } else {
    const turn = (n(host, "angle") * Math.PI) / 180
    const [u, v] = [n(child, "x") + along, n(child, "y") + across]
    Object.assign(child, { x: n(host, "x") + u * Math.cos(turn) - v * Math.sin(turn), y: n(host, "y") + u * Math.sin(turn) + v * Math.cos(turn), z: n(host, "z") + n(child, "z") + up, angle: n(host, "angle") + n(child, "angle") })
  }
  child.host = idOf(host)
  const hosted = items(host.hosted)
  if (OPENINGS.includes(type)) {
    const reason = outside(child, host)
    if (reason) refuse(reason)
    const other = hosted.find((entry) => shared(opening(child), opening(entry)) > 1e-9)
    if (other) refuse(`${type} overlaps ${idOf(other)}`)
  }
  return { hosted: { ...host, hosted: list([...hosted, child]) }, placed: child }
}

const germanExtent = (reason: string) => {
  const [, from, to, , extent, limit] = reason.match(/spans (\S+) to (\S+) m (along|across) a (length|height) of (\S+) m/)!
  return `${from} bis ${to} m bei ${limit} m ${extent === "length" ? "Länge" : "Höhe"}`.replaceAll(".", ",")
}

function check(model: Record_, german: boolean): Record_ {
  const visits = walk(model)
  const findings: Record_[] = []
  const add = (code: string, severity: string, id: string, en: string, de: string) => findings.push(record("finding", { code, severity, element: id, text: german ? de : en }))
  const counts = new Map<string, number>()
  for (const visit of visits) counts.set(idOf(visit.node), (counts.get(idOf(visit.node)) ?? 0) + 1)
  for (const [id, count] of [...counts].sort()) if (count > 1) add("duplicateId", "error", id, `${id} occurs ${count} times`, `${id} kommt ${count}-mal vor`)
  for (const { node, parent } of visits) {
    const holes = items(node.hosted).filter((child) => OPENINGS.includes(kind(child)))
    holes.forEach((hole, index) => {
      const reason = outside(hole, node)
      if (reason) add("openingOutsideHost", "error", idOf(hole), reason, `${idOf(hole)} liegt außerhalb seines Bauteils ${idOf(node)}: ${germanExtent(reason)}`)
      for (const other of holes.slice(index + 1)) if (shared(opening(hole), opening(other)) > 1e-9) add("openingOverlap", "error", idOf(hole), `${idOf(hole)} overlaps ${idOf(other)}`, `${idOf(hole)} überschneidet ${idOf(other)}`)
    })
    if (OPENINGS.includes(kind(node)) && parent >= 0 && !items(visits[parent].node.hosted).length) add("openingWithoutHost", "warning", idOf(node), `${idOf(node)} is not placed in a host`, `${idOf(node)} sitzt in keinem Bauteil`)
  }
  for (const { node } of visits.filter((visit) => kind(visit.node) === "story")) {
    const rooms = items(node.spaces).filter((space) => n(space, "width") > 0)
    const bounds = (space: Record_): Box => [n(space, "x"), n(space, "y"), n(space, "x") + n(space, "width"), n(space, "y") + n(space, "area") / n(space, "width")]
    rooms.sort((a, b) => n(a, "x") - n(b, "x"))
    rooms.forEach((room, index) => {
      for (const other of rooms.slice(index + 1)) {
        const area = shared(bounds(room), bounds(other))
        if (area > 1e-9) add("spaceOverlap", "error", idOf(room), `${idOf(room)} overlaps ${idOf(other)} by ${shown(area)} m²`, `${idOf(room)} überschneidet ${idOf(other)} um ${String(shown(area)).replace(".", ",")} m²`)
      }
    })
  }
  for (const { node } of visits) if (["wall", "slab", "roof", "column", "beam", "foundation"].includes(kind(node)) && !node.material && !items(node.layers).length) add("missingMaterial", "warning", idOf(node), `${idOf(node)} has no material`, `${idOf(node)} hat kein Material`)
  return { findings: list(findings), count: number(findings.length), passed: boolean(!findings.some((finding) => finding.severity === "error")) }
}

const nodeRecord = (visits: Visit[], index: number) => {
  const { node, parent, depth } = visits[index]
  return record("node", { id: idOf(node), type: kind(node), name: String(node.name ?? ""), parent: parent < 0 ? "" : idOf(visits[parent].node), depth })
}

function evaluate(operator: string, input: Record_): Record_ {
  const [, group, name = ""] = operator.split(".")
  if (group === undefined) return refuse("unknown operator")
  if (!name) return component(group, input)
  if (group === "element") return { [name]: element(name, input) }
  const args = new Arguments(input, {
    name: { building: "Building", site: "Site", zone: "Zone", group: "Group", setProperty: "Property", getProperty: "Property", byProperty: "Property" }[name] ?? "",
    elevation: 0, height: 3, latitude: 0, longitude: 0, trueNorth: 0, extension: 1, base: 0, prefix: "Level", category: "Thermal", along: 0, across: 0, up: 0,
    set: name === "setProperty" ? "Pset_Custom" : "", value: "", system: "Uniclass", code: "EF_25_10", thickness: 0.1, function: "Structure", type: "wall", story: "0", id: "", language: "en",
  })
  const model = () => walk(args.element("model", MODELS))
  const found = (elements: Record_[]) => ({ count: number(elements.length), elements: list(elements) })
  const floors = (key: string, kinds: string[]) => walk(args.element(key, kinds)).map((visit) => visit.node).filter((node) => kind(node) === "story").map(floor)
  const measured = () => walk(args.element("model", MODELS)).map((visit) => visit.node)
  const total = (values: number[]) => values.reduce((a, b) => a + b, 0)
  const wrap = (value: Value) => (typeof value === "boolean" ? boolean(value) : typeof value === "string" ? text(value) : number(value as number))
  const properties = (element: Record_) => Object.entries((element.properties ?? {}) as Record<string, Record_>)
  const lookup = (element: Record_, set: string, key: string) => properties(element).find(([other, values]) => (!set || other === set) && values[key] !== undefined)?.[1][key]
  const required = (key: string) => args.text(key) || refuse(`${key} must not be empty`)
  switch (name) {
    case "story": {
      const parts = args.elements("elements", PARTS)
      const slab = input.slab ? { slab: args.element("slab", ["slab"]) } : {}
      return { story: { ...story(args.text("name"), args.number("elevation"), args.positive("height"), parts), ...slab } }
    }
    case "building": {
      const stories = args.elements("stories", ["story"])
      return { building: { ...identify(record("building"), args.text("name")), stories: list(stories) } }
    }
    case "site": {
      const [latitude, longitude] = [args.number("latitude"), args.number("longitude")]
      if (Math.abs(latitude) > 90 || Math.abs(longitude) > 180) refuse("latitude must be within 90 and longitude within 180 degrees")
      const fields = { latitude, longitude, elevation: args.number("elevation"), trueNorth: args.number("trueNorth") }
      return { site: { ...identify(record("site", fields), args.text("name")), buildings: list(args.elements("buildings", ["building"])) } }
    }
    case "grid": {
      const axes = (key: string, fallback: number[]) => {
        const spacings = args.numbers(key, fallback)
        if (spacings.some((spacing) => spacing <= 0)) refuse(`${key} must be greater than zero`)
        return spacings.reduce((all, spacing) => [...all, all[all.length - 1] + spacing], [0])
      }
      const [xs, ys] = [axes("xSpacings", [6, 6]), axes("ySpacings", [5])]
      const reach = args.nonNegative("extension")
      const point = (x: number, y: number) => record("point", { x, y, z: 0 })
      const line = (label: string, start: Value, end: Value) => record("gridLine", { label, start, end })
      const letter = (index: number) => String.fromCharCode(65 + index)
      const lines = [...xs.map((x, i) => line(String(i + 1), point(x, -reach), point(x, ys.at(-1)! + reach))), ...ys.map((y, i) => line(letter(i), point(-reach, y), point(xs.at(-1)! + reach, y)))]
      return { grid: identify(record("grid", { lines: list(lines) }), ""), points: list(ys.flatMap((y) => xs.map((x) => point(x, y)))), labels: list(ys.flatMap((_, row) => xs.map((_, column) => text(`${letter(row)}/${column + 1}`)))) }
    }
    case "storeys": {
      const heights = args.numbers("heights", [3, 3, 3])
      if (heights.some((height) => height <= 0)) refuse("heights must be greater than zero")
      const elevations = heights.map((_, level) => args.number("base") + total(heights.slice(0, level)))
      return { stories: list(heights.map((height, level) => story(`${args.text("prefix")} ${level}`.trim(), elevations[level], height, [], level))), elevations: list(elevations.map(number)) }
    }
    case "populate": {
      const target = args.element("story", ["story"])
      const parts = [...items(target.elements), ...items(target.spaces), ...args.elements("elements", PARTS)]
      return { populated: { ...target, elements: list(parts.filter((part) => kind(part) !== "space")), spaces: list(parts.filter((part) => kind(part) === "space")) } }
    }
    case "zone": {
      const spaces = args.elements("spaces", ["space"])
      return { zone: identify(record("zone", { category: args.text("category"), members: list(spaces.map((space) => text(idOf(space)))), area: total(spaces.map((space) => n(space, "area"))) }), args.text("name")) }
    }
    case "group":
      return { group: identify(record("group", { members: list(args.elements("elements", PARTS).map((part) => text(idOf(part)))) }), args.text("name")) }
    case "place":
      return place(args)
    case "setProperty": {
      const element = args.element("element", ANY)
      const [set, key, value] = [required("set"), required("name"), args.scalar("value")]
      const sets = (element.properties ?? {}) as Record_
      return { updated: { ...element, properties: { ...sets, [set]: { ...(sets[set] as Record_), [key]: value } } } }
    }
    case "getProperty": {
      const element = args.element("element", ANY)
      const [set, key] = [args.text("set"), required("name")]
      const value = lookup(element, set, key)
      return value === undefined ? refuse(`${kind(element)} has no property ${key}${set ? ` in ${set}` : ""}`) : { value: wrap(value) }
    }
    case "properties": {
      const all = properties(args.element("element", ANY)).flatMap(([set, values]) => Object.entries(values).map(([key, value]) => [`${set}.${key}`, value] as const))
      return { names: list(all.map(([key]) => text(key))), values: list(all.map(([, value]) => wrap(value))) }
    }
    case "classify": {
      const element = args.element("element", ANY)
      const [system, code] = [required("system"), required("code")]
      return { updated: { ...element, classifications: { ...(element.classifications as Record_), [system]: code } } }
    }
    case "layer": {
      const material = args.element("material", ["material"])
      return { layer: record("layer", { material, thickness: args.positive("thickness"), function: args.choice("function", ["Structure", "Substrate", "Insulation", "Finish", "Membrane", "Core"]) }) }
    }
    case "setLayers": {
      const element = args.element("element", ["wall", "slab", "roof"])
      const layers = args.elements("layers", ["layer"])
      if (!layers.length) refuse("layers needs at least one layer")
      return { updated: { ...element, thickness: total(layers.map((layer) => n(layer, "thickness"))), layers: list(layers) } }
    }
    case "layers": {
      const element = args.element("element", ["wall", "slab", "roof"])
      return { layers: list(items(element.layers)), thickness: number(n(element, "thickness")) }
    }
    case "byType": {
      const type = args.text("type")
      return found(model().map((visit) => visit.node).filter((node) => kind(node) === type))
    }
    case "byStory": {
      const wanted = String(args.scalar("story"))
      const stories = model().map((visit) => visit.node).filter((node) => kind(node) === "story")
      const target = stories.find((node) => node.name === wanted) ?? (/^\d+$/.test(wanted) ? stories[Number(wanted)] : undefined)
      return target ? found(walk(target).slice(1).map((visit) => visit.node)) : refuse(`the model has no story ${wanted}`)
    }
    case "byProperty": {
      const [set, key, value] = [args.text("set"), args.text("name"), args.scalar("value")]
      return found(model().map((visit) => visit.node).filter((node) => lookup(node, set, key) === value))
    }
    case "count": {
      const parts = model().slice(1).map((visit) => kind(visit.node))
      const types = [...new Set(parts)].sort()
      return { count: number(parts.length), types: list(types.map(text)), counts: list(types.map((type) => number(parts.filter((part) => part === type).length))) }
    }
    case "tree": {
      const visits = model()
      const lines = visits.map(({ node, depth }) => "  ".repeat(depth) + [kind(node), node.name].filter(Boolean).join(" "))
      return { nodes: list(visits.map((_, index) => nodeRecord(visits, index))), text: text(lines.join("\n")) }
    }
    case "parents":
    case "children": {
      const visits = model()
      const id = args.text("id")
      const start = id ? visits.findIndex((visit) => idOf(visit.node) === id) : 0
      if (start < 0) refuse(`the model has no element ${id}`)
      if (name === "children") return { children: list(childrenOf(visits[start].node)) }
      const ancestors = []
      for (let index = visits[start].parent; index >= 0; index = visits[index].parent) ancestors.push(nodeRecord(visits, index))
      return { ancestors: list(ancestors) }
    }
    case "floorArea":
      return { floorArea: number(total(floors("building", ["building"]).map((entry) => entry.enclosed))) }
    case "grossVolume":
      return { grossVolume: number(total(floors("building", ["building"]).map((entry) => entry.enclosed * n(entry.story, "height")))) }
    case "area":
    case "volume": {
      const type = args.text("type")
      const elements = measured().filter((node) => kind(node) === type)
      const sum = (area: (element: Record_) => number | undefined) => total(elements.map((element) => (name === "area" ? area(element) : volume(element, area)) ?? refuse(`${type} has no ${name === "area" ? "face area" : "volume"}`)))
      return { gross: number(sum(grossArea)), net: number(sum(netArea)), count: number(elements.length) }
    }
    case "wallLength": {
      const walls = measured().filter((node) => kind(node) === "wall")
      return { length: number(total(walls.map((wall) => n(wall, "length")))), count: number(walls.length) }
    }
    case "windowToFloor": {
      const windows = total(walk(args.element("model", ["site", "building", "story"])).filter((visit) => kind(visit.node) === "window").map((visit) => boxArea(opening(visit.node))))
      const area = total(floors("model", ["site", "building", "story"]).map((entry) => entry.gross))
      return area > 0 ? { ratio: number(windows / area), windowArea: number(windows), floorArea: number(area) } : refuse("the model has no floor area")
    }
    case "materials": {
      const totals = new Map<string, [number, number]>()
      const add = (material: Record_, amount: number) => {
        const [volume, mass] = totals.get(String(material.name)) ?? [0, 0]
        totals.set(String(material.name), [volume + amount, mass + amount * n(material, "density")])
      }
      for (const element of measured()) {
        const layers = items(element.layers)
        const solid = volume(element, netArea)
        if (layers.length) for (const layer of layers) add(layer.material as Record_, netArea(element)! * n(layer, "thickness"))
        else if (element.material && solid !== undefined) add(element.material as Record_, solid)
      }
      const rows = [...totals].sort()
      return { materials: list(rows.map(([key]) => text(key))), volumes: list(rows.map(([, row]) => number(row[0]))), masses: list(rows.map(([, row]) => number(row[1]))) }
    }
    case "storyAreas": {
      const all = floors("building", ["site", "building"])
      return { names: list(all.map((entry) => text(String(entry.story.name)))), gross: list(all.map((entry) => number(entry.gross))), net: list(all.map((entry) => number(entry.net))), grossTotal: number(total(all.map((entry) => entry.gross))), netTotal: number(total(all.map((entry) => entry.net))) }
    }
    case "model":
      return check(args.element("model", MODELS), args.choice("language", ["en", "de"]) === "de")
  }
  return refuse(`unknown operator ${operator}`)
}

const raw = (value: unknown): Value =>
  Array.isArray(value) ? list(value.map(raw)) : value && typeof value === "object" ? Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, raw(entry)])) : (value as Value)

function wired(value: unknown, outputs: Map<string, Record_>): Value {
  if (typeof value === "number") return number(value)
  if (typeof value === "string") return text(value)
  if (typeof value === "boolean") return boolean(value)
  if (Array.isArray(value)) return list(value.map((item) => wired(item, outputs)))
  const reference = (value as { $ref?: string }).$ref
  if (!reference) return raw(value)
  const [alias, channel] = reference.split(".")
  return outputs.get(alias)![channel] ?? refuse(`no output ${reference}`)
}

const inputOf = (entry: Case, outputs: Map<string, Record_>): Record_ => Object.fromEntries(Object.entries(entry.input ?? {}).map(([key, value]) => [key, wired(value, outputs)]))
const at = (value: Value, path: string): Value => path.split(".").reduce<Value>((node, key) => (node && typeof node === "object" ? (node[key] ?? null) : null), value)

const cases = fixture.cases as unknown as Case[]

test.each(cases.map((entry) => [entry.name, entry] as const))("%s", (_, entry) => {
  const outputs = new Map<string, Record_>()
  for (const step of entry.steps ?? []) outputs.set(step.as, evaluate(step.operator, inputOf(step, outputs)))
  const run = () => evaluate(entry.operator, inputOf(entry, outputs))
  if (entry.refusal !== undefined) return expect(run).toThrow(new Refusal(entry.refusal))
  const output = run()
  for (const [path, expected] of Object.entries(entry.expect!)) {
    if (typeof expected === "number") expect(at(output, path) as number).toBeCloseTo(expected, 6)
    else expect(at(output, path)).toEqual(expected)
  }
})

test("every translated operator has a normal, an edge and a refusal case", () => {
  for (const operator of Object.keys(translations)) expect(cases.filter((entry) => entry.operator === operator).length, operator).toBeGreaterThanOrEqual(3)
})

test("ids are stable and depend on the content", () => {
  expect(element("wall", {}).id).toBe(element("wall", {}).id)
  expect(element("wall", {}).id).not.toBe(element("wall", { length: number(5) }).id)
})
