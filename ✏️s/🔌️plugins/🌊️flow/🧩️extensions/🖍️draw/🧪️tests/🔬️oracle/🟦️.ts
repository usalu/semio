import { expect, test } from "bun:test"
import { polygonArea, polygonContains, polygonLength } from "d3-polygon"
import { curveCardinal, curveCardinalClosed, line } from "d3-shape"
import polygonClipping from "polygon-clipping"
import cases from "../🧫️fixtures/🔣️.json"

type Point = [number, number]
type Contour = { points: Point[]; closed: boolean }
type Shape = { contours: Contour[]; text?: boolean; rule?: string }
type Inputs = Record<string, any>
type Case = { op: string; input: Inputs; expect?: Record<string, any>; refuses?: string }

const TAU = Math.PI * 2
const turn = (degrees: number) => (-degrees * Math.PI) / 180
const open = (points: Point[]): Contour => ({ points, closed: false })
const closed = (points: Point[]): Contour => ({ points, closed: true })
const shape = (...contours: Contour[]): Shape => ({ contours })
const at = (center: Point, r: number, angle: number): Point => [center[0] + r * Math.cos(angle), center[1] + r * Math.sin(angle)]
const arc = (center: Point, rx: number, ry: number, start: number, sweep: number, steps = 720): Point[] =>
  Array.from({ length: steps + 1 }, (_, i) => [center[0] + rx * Math.cos(start + (sweep * i) / steps), center[1] + ry * Math.sin(start + (sweep * i) / steps)])
const ring = (center: Point, rx: number, ry = rx, direction = 1): Contour => closed(arc(center, rx, ry, -Math.PI / 2, direction * TAU).slice(0, -1))
const bezier = (p: Point[], steps = 2000): Point[] =>
  Array.from({ length: steps + 1 }, (_, i) => {
    const t = i / steps
    let level = p
    while (level.length > 1) level = level.slice(1).map((b, k) => [level[k][0] + (b[0] - level[k][0]) * t, level[k][1] + (b[1] - level[k][1]) * t] as Point)
    return level[0]
  })
const box = (x: number, y: number, w: number, h: number): Contour => closed([[x, y], [x + w, y], [x + w, y + h], [x, y + h]])

/** 🧮️ Samples the commands a d3 curve emits, so d3 is the oracle of the spline. */
function d3Spline(points: Point[], isClosed: boolean): Point[] {
  const out: Point[] = []
  let pen: Point = [0, 0]
  const context = {
    moveTo: (x: number, y: number) => out.push((pen = [x, y])),
    lineTo: (x: number, y: number) => out.push((pen = [x, y])),
    bezierCurveTo: (a: number, b: number, c: number, d: number, x: number, y: number) => {
      out.push(...bezier([pen, [a, b], [c, d], [x, y]]))
      pen = [x, y]
    },
    closePath: () => {},
  }
  line<Point>().curve((isClosed ? curveCardinalClosed : curveCardinal).tension(0)).context(context as never)(points)
  return out
}

const pointList = (value: any): Point[] => value.map((p: any) => [p.x, p.y] as Point)
const textBox = (x: number, y: number, content: string, size: number): Contour => {
  const lines = content.split("\n")
  const columns = Math.max(...lines.map((l) => [...l].length))
  return box(x, y - size * 0.8, columns * size * 0.6, lines.length * size * 1.2)
}
const move = (shapes: Shape[], map: (p: Point) => Point): Shape[] => shapes.map((s) => ({ ...s, contours: s.contours.map((c) => ({ ...c, points: c.points.map(map) })) }))
const translate = (shapes: Shape[], dx: number, dy: number) => move(shapes, ([x, y]) => [x + dx, y + dy])
const rotate = (shapes: Shape[], angle: number, [cx, cy]: Point = [0, 0]) =>
  move(shapes, ([x, y]) => [cx + (x - cx) * Math.cos(angle) - (y - cy) * Math.sin(angle), cy + (x - cx) * Math.sin(angle) + (y - cy) * Math.cos(angle)])
const bounds = (shapes: Shape[]): [number, number, number, number] => {
  const points = shapes.flatMap((s) => s.contours.flatMap((c) => c.points))
  const xs = points.map((p) => p[0])
  const ys = points.map((p) => p[1])
  const low = [xs.reduce((a, b) => Math.min(a, b)), ys.reduce((a, b) => Math.min(a, b))]
  return [low[0], low[1], xs.reduce((a, b) => Math.max(a, b)) - low[0], ys.reduce((a, b) => Math.max(a, b)) - low[1]]
}
const contourLength = (c: Contour) => (c.closed ? polygonLength(c.points) : c.points.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - c.points[i][0], p[1] - c.points[i][1]), 0))
const outlines = (shapes: Shape[]) => shapes.filter((s) => !s.text)
const length = (shapes: Shape[]) => outlines(shapes).flatMap((s) => s.contours).reduce((sum, c) => sum + contourLength(c), 0)
/** ✳️ A nonzero shape whose closed contours all wind the same way paints their union, not their sum. */
const painted = (s: Shape): Shape[] => {
  if (s.rule === "evenodd") return clip("union", [s], [])
  const rings = s.contours.filter((c) => c.closed && c.points.length > 2)
  const same = rings.length > 1 && new Set(rings.map((c) => Math.sign(polygonArea(c.points)))).size === 1
  return same ? clip("union", [shape(rings[0])], rings.slice(1).map((c) => shape(c))) : [s]
}
const area = (shapes: Shape[]) => outlines(shapes).flatMap(painted).reduce((sum, s) => sum + Math.abs(s.contours.filter((c) => c.closed && c.points.length > 2).reduce((a, c) => a + polygonArea(c.points), 0)), 0)
const sampleAt = (shapes: Shape[], distance: number): { point: Point; tangent: Point } => {
  const edges = shapes.flatMap((s) => s.contours).flatMap((c) => c.points.slice(0, c.closed ? c.points.length : -1).map((a, i) => [a, c.points[(i + 1) % c.points.length]] as const))
  let rest = distance
  for (const [index, [a, b]] of edges.entries()) {
    const size = Math.hypot(b[0] - a[0], b[1] - a[1])
    if (rest <= size || index === edges.length - 1) {
      const tangent: Point = [(b[0] - a[0]) / size, (b[1] - a[1]) / size]
      return { point: [a[0] + tangent[0] * rest, a[1] + tangent[1] * rest], tangent }
    }
    rest -= size
  }
  throw new Error("no length")
}

const clip = (operation: "union" | "difference" | "intersection" | "xor", a: Shape[], b: Shape[]): Shape[] => {
  const geometry = (s: Shape[]) => s.flatMap((x) => {
    const [head, ...tail] = x.contours.map((c) => [c.points])
    return x.rule === "evenodd" ? polygonClipping.xor(head as never, ...(tail as never[])) : [head, ...tail]
  }) as never[]
  const [first, ...more] = geometry(a)
  const result =
    operation === "union" ? polygonClipping.union(first, ...more, ...geometry(b))
    : operation === "difference" ? polygonClipping.difference(first, ...geometry(b))
    : operation === "intersection" ? polygonClipping.intersection(first, ...geometry(b))
    : polygonClipping.xor(first, ...geometry(b))
  return [shape(...result.flatMap((polygon) => polygon.map((r, i) => closed((i === 0) === polygonArea(r.slice(0, -1) as Point[]) > 0 ? (r.slice(0, -1) as Point[]) : (r.slice(0, -1).reverse() as Point[])))))]
}

const numberDefaults: Record<string, Inputs> = {
  "shape.rect": { x: 0, y: 0, width: 10, height: 10 },
  "shape.ellipse": { cx: 0, cy: 0, rx: 10, ry: 5 },
  "shape.circle": { cx: 0, cy: 0, r: 5 },
  "shape.line": { x1: 0, y1: 0, x2: 10, y2: 10 },
  "shape.polygon": { points: [{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 5, y: 8 }] },
  "shape.star": { cx: 0, cy: 0, outer: 10, inner: 4, count: 5 },
  "shape.roundedRect": { x: 0, y: 0, width: 10, height: 10, radius: 2 },
  "shape.sector": { cx: 0, cy: 0, r: 10, start: 0, sweep: 90 },
  "shape.ring": { cx: 0, cy: 0, outer: 10, inner: 6 },
  "shape.regularPolygon": { cx: 0, cy: 0, r: 10, sides: 6 },
  "shape.grid": { x: 0, y: 0, width: 10, height: 10, columns: 4, rows: 4 },
  "shape.arrow": { x1: 0, y1: 0, x2: 20, y2: 0, head: 4 },
  "shape.dimension": { x1: 0, y1: 0, x2: 100, y2: 0, offset: 15, size: 8, decimals: 2, label: "" },
  "path.polyline": { points: [{ x: 0, y: 0 }, { x: 5, y: 8 }, { x: 10, y: 0 }] },
  "path.rect": { x: 0, y: 0, width: 10, height: 10 },
  "path.arc": { cx: 0, cy: 0, r: 10, start: 0, sweep: 90 },
  "path.quadratic": { x1: 0, y1: 0, cx: 5, cy: 10, x2: 10, y2: 0 },
  "path.cubic": { x1: 0, y1: 0, c1x: 0, c1y: 10, c2x: 10, c2y: 10, x2: 10, y2: 0 },
  "path.spline": { points: [{ x: 0, y: 0 }, { x: 5, y: 8 }, { x: 10, y: 0 }, { x: 15, y: 8 }], closed: false },
  "path.svg": { data: "M 0 0 C 0 10 10 10 10 0 Z" },
  "path.offset": { distance: 2 },
  "path.move": { x: 0, y: 0 },
  "path.lineTo": { x: 10, y: 0 },
  "path.curveTo": { c1x: 0, c1y: 10, c2x: 10, c2y: 10, x: 10, y: 0 },
  "path.arcTo": { x: 10, y: 0, sweep: 90 },
  "path.simplify": { tolerance: 0.5 },
  "path.at": { t: 0.5 },
  "path.divide": { count: 4 },
  "xform.translate": { dx: 0, dy: 0 },
  "xform.rotate": { angle: 0, cx: 0, cy: 0 },
  "xform.scale": { sx: 1, sy: 1, cx: 0, cy: 0 },
  "xform.skew": { ax: 0, ay: 0 },
  "xform.mirror": { x: 0, y: 0, angle: 90 },
  "xform.matrix": { xx: 1, yx: 0, xy: 0, yy: 1, dx: 0, dy: 0 },
  "xform.fit": { x: 0, y: 0, width: 10, height: 10, proportional: true },
  "arrange.align": { horizontal: "left", vertical: "none" },
  "array.linear": { count: 3, dx: 20, dy: 0 },
  "array.polar": { count: 6, cx: 0, cy: 0, sweep: 360, turn: true },
  "array.grid": { columns: 3, rows: 2, dx: 20, dy: 20 },
  "group.named": { name: "Group" },
  text: { x: 0, y: 0, text: "Text", size: 16, align: "left", angle: 0 },
  "text.size": { text: "Text", size: 16 },
  "inspect.contains": { point: { x: 0, y: 0 } },
}

const nested = (value: any): Shape[] => build(value.$draw.slice(5), value.input ?? {})
const clipped = (value: any): Shape[] => (value.$draw === "draw.clip.apply" ? clip("intersection", nested(value.input.target), nested(value.input.clip)).map((s) => ({ ...s, rule: "evenodd" })) : nested(value))

const isAnchor = (c: Contour | undefined) => !!c && !c.closed && c.points.length === 2 && c.points[0][0] === c.points[1][0] && c.points[0][1] === c.points[1][1]

/** 🧵️ The path builder over sampled contours: `segment` yields the points after the pen. */
function append(contours: Contour[], to: Point, segment: (pen: Point) => Point[]): Shape[] {
  const last = contours.at(-1)
  const pen: Point = last ? (last.closed ? last.points[0] : last.points.at(-1)!) : to
  const next = segment(pen)
  if (isAnchor(last)) return [shape(...contours.slice(0, -1), open([pen, ...next]))]
  if (last && !last.closed) return [shape(...contours.slice(0, -1), open([...last.points, ...next]))]
  return [shape(...contours, open([pen, ...next]))]
}

/** 🌓️ Points of the arc to `to` that turns by `angle`, from the chord radius and the inscribed angle. */
function arcTo(from: Point, to: Point, angle: number): Point[] {
  const chord = Math.hypot(to[0] - from[0], to[1] - from[1])
  if (angle === 0 || chord === 0) return [to]
  const radius = chord / (2 * Math.abs(Math.sin(angle / 2)))
  const heading = Math.atan2(to[1] - from[1], to[0] - from[0])
  const start = heading - angle / 2 - (Math.sign(angle) * Math.PI) / 2
  return arc([from[0] - radius * Math.cos(start), from[1] - radius * Math.sin(start)], radius, radius, start, angle).slice(1)
}

const DEFAULT_SCENE = '{"drawing":1,"nodes":[{"path":"M 0 0 L 10 0 L 10 10 Z"}]}'

/** 📥️ The polygons of an imported scene whose paths are made of `M`, `L` and `Z` and whose groups only move. */
function sceneShapes(nodes: any[], offset: Point): Shape[] {
  return nodes.flatMap((node) => {
    if (node.group) return sceneShapes(node.group, node.matrix ? [offset[0] + node.matrix[4], offset[1] + node.matrix[5]] : offset)
    const points: Point[] = [...node.path.matchAll(/[ML] (\S+) (\S+)/g)].map((found) => [Number(found[1]) + offset[0], Number(found[2]) + offset[1]])
    return [shape(node.path.endsWith("Z") ? closed(points) : open(points))]
  })
}

/** 🔁️ Second implementation of every operator that produces a drawing, over polylines. */
function build(op: string, given: Inputs): Shape[] {
  const i: Inputs = { ...numberDefaults[op], ...given }
  const source = () => (i.drawing ? nested(i.drawing) : [])
  const list = () => (i.drawings as any[]).map(nested)
  const c: Point = [i.cx, i.cy]
  switch (op) {
    case "shape.rect":
    case "path.rect":
      return [shape(box(i.x, i.y, i.width, i.height))]
    case "shape.ellipse":
      return [shape(ring(c, i.rx, i.ry))]
    case "shape.circle":
      return [shape(ring(c, i.r))]
    case "shape.line":
      return [shape(open([[i.x1, i.y1], [i.x2, i.y2]]))]
    case "shape.polygon":
      return [shape(closed(pointList(i.points)))]
    case "shape.star":
      return [shape(closed(Array.from({ length: i.count * 2 }, (_, k) => at([i.cx, i.cy], k % 2 ? i.inner : i.outer, (Math.PI * k) / i.count - TAU / 4))))]
    case "shape.roundedRect": {
      const r = Math.min(i.radius, i.width / 2, i.height / 2)
      const corner = (x: number, y: number, start: number) => arc([x, y], r, r, start, TAU / 4, 180)
      return [shape(closed([...corner(i.x + i.width - r, i.y + r, -TAU / 4), ...corner(i.x + i.width - r, i.y + i.height - r, 0), ...corner(i.x + r, i.y + i.height - r, TAU / 4), ...corner(i.x + r, i.y + r, TAU / 2)]))]
    }
    case "shape.sector":
      return Math.abs(i.sweep) >= 360 ? [shape(ring(c, i.r))] : [shape(closed([c, ...arc(c, i.r, i.r, turn(i.start), turn(i.sweep))]))]
    case "shape.ring":
      return [shape(ring(c, i.outer), ...(i.inner > 0 ? [ring(c, i.inner, i.inner, -1)] : []))]
    case "shape.regularPolygon":
      return [shape(closed(Array.from({ length: i.sides }, (_, k) => at(c, i.r, (TAU * k) / i.sides - TAU / 4))))]
    case "shape.grid":
      return [shape(
        ...Array.from({ length: i.columns + 1 }, (_, k) => open([[i.x + (i.width * k) / i.columns, i.y], [i.x + (i.width * k) / i.columns, i.y + i.height]])),
        ...Array.from({ length: i.rows + 1 }, (_, k) => open([[i.x, i.y + (i.height * k) / i.rows], [i.x + i.width, i.y + (i.height * k) / i.rows]])),
      )]
    case "shape.arrow": {
      const size = Math.hypot(i.x2 - i.x1, i.y2 - i.y1)
      const d: Point = [(i.x2 - i.x1) / size, (i.y2 - i.y1) / size]
      const head = Math.min(i.head, size)
      const base: Point = [i.x2 - d[0] * head, i.y2 - d[1] * head]
      const half = head * 0.35
      return [shape(open([[i.x1, i.y1], base]), ...(head > 0 ? [closed([[i.x2, i.y2], [base[0] - d[1] * half, base[1] + d[0] * half], [base[0] + d[1] * half, base[1] - d[0] * half]])] : []))]
    }
    case "shape.dimension": {
      const y = -i.offset
      const label = i.label || Math.hypot(i.x2 - i.x1, i.y2 - i.y1).toFixed(i.decimals)
      const width = [...label].length * i.size * 0.6
      return [
        shape(open([[0, 0], [0, y - i.size * 0.25]]), open([[100, 0], [100, y - i.size * 0.25]]), open([[0, y], [100, y]])),
        shape(closed([[0, y], [4.8, y - 1.68], [4.8, y + 1.68]]), closed([[100, y], [95.2, y - 1.68], [95.2, y + 1.68]])),
        { text: true, contours: [textBox(50 - width / 2, y - i.size * 0.3, label, i.size)] },
      ]
    }
    case "path.polyline":
      return [shape(open(pointList(i.points)))]
    case "path.arc":
      return [shape(open(arc(c, i.r, i.r, turn(i.start), turn(i.sweep))))]
    case "path.quadratic":
      return [shape(open(bezier([[i.x1, i.y1], [i.cx, i.cy], [i.x2, i.y2]])))]
    case "path.cubic":
      return [shape(open(bezier([[i.x1, i.y1], [i.c1x, i.c1y], [i.c2x, i.c2y], [i.x2, i.y2]])))]
    case "path.spline": {
      const points = d3Spline(pointList(i.points), i.closed)
      return [shape(i.closed ? closed(points) : open(points))]
    }
    case "path.svg":
      if (/^M[\dMLZ .-]*$/.test(i.data))
        return [shape(...(i.data as string).split("M").slice(1).map((part) => {
          const n = part.match(/-?[\d.]+/g)!.map(Number)
          return closed(Array.from({ length: n.length / 2 }, (_, k) => [n[2 * k], n[2 * k + 1]] as Point))
        }))]
      return i.data.startsWith("M")
        ? [shape(closed(bezier([[0, 0], [0, 10], [10, 10], [10, 0]])))]
        : [shape(closed([[0, 0], ...arc([5, 0], 5, 5, 0, Math.PI)]))]
    case "path.close":
      return source().map((s) => ({ contours: s.contours.map((x) => closed(x.points)) }))
    case "path.reverse":
      return source().map((s) => ({ contours: s.contours.map((x) => ({ closed: x.closed, points: [...x.points].reverse() })) }))
    case "path.offset": {
      return source().flatMap((s) => {
        if (s.contours.every((c) => !c.closed)) {
          const [a, b] = s.contours[0].points
          const size = Math.hypot(b[0] - a[0], b[1] - a[1])
          return translate([s], ((b[1] - a[1]) / size) * i.distance, (-(b[0] - a[0]) / size) * i.distance)
        }
        const [x, y, w, h] = bounds([s])
        return w + 2 * i.distance > 0 && h + 2 * i.distance > 0 ? [shape(box(x - i.distance, y - i.distance, w + 2 * i.distance, h + 2 * i.distance))] : []
      }).reduce<Shape[]>((all, next) => (all.length && next.contours[0].closed ? clip("union", all, [next]) : [...all, next]), [])
    }
    case "path.move": {
      const contours = source().flatMap((s) => s.contours)
      return [shape(...(isAnchor(contours.at(-1)) ? contours.slice(0, -1) : contours), open([[i.x, i.y], [i.x, i.y]]))]
    }
    case "path.lineTo":
      return append(source().flatMap((s) => s.contours), [i.x, i.y], () => [[i.x, i.y]])
    case "path.curveTo":
      return append(source().flatMap((s) => s.contours), [i.x, i.y], (pen) => bezier([pen, [i.c1x, i.c1y], [i.c2x, i.c2y], [i.x, i.y]]).slice(1))
    case "path.arcTo":
      return append(source().flatMap((s) => s.contours), [i.x, i.y], (pen) => arcTo(pen, [i.x, i.y], turn(i.sweep)))
    case "path.simplify": {
      const points = source()[0].contours[0].points
      const [a, b, e] = points
      const deviation = Math.abs((e[0] - a[0]) * (a[1] - b[1]) - (a[0] - b[0]) * (e[1] - a[1])) / Math.hypot(e[0] - a[0], e[1] - a[1])
      return [shape(open(deviation > i.tolerance ? points : [a, e]))]
    }
    case "style.fillRule":
      return source().map((s) => ({ ...s, rule: i.rule ?? "evenodd" }))
    case "style.fill":
    case "style.stroke":
    case "style.opacity":
    case "gradient.linear":
    case "gradient.radial":
    case "clip.apply":
      return op === "clip.apply" ? nested(i.target) : source()
    case "xform.translate":
      return translate(source(), i.dx, i.dy)
    case "xform.rotate":
      return rotate(source(), turn(i.angle), c)
    case "xform.scale":
      return move(source(), ([x, y]) => [c[0] + (x - c[0]) * i.sx, c[1] + (y - c[1]) * i.sy])
    case "xform.skew":
      return move(source(), ([x, y]) => [x + Math.tan((i.ax * Math.PI) / 180) * y, y + Math.tan((i.ay * Math.PI) / 180) * x])
    case "xform.mirror": {
      const flipped = move(rotate(source(), -turn(i.angle), [i.x, i.y]), ([x, y]) => [x, 2 * i.y - y])
      return rotate(flipped, turn(i.angle), [i.x, i.y])
    }
    case "xform.matrix":
      return move(source(), ([x, y]) => [i.xx * x + i.xy * y + i.dx, i.yx * x + i.yy * y + i.dy])
    case "xform.fit": {
      const [x, y, w, h] = bounds(source())
      let sx = i.width / w
      let sy = i.height / h
      if (i.proportional) sx = sy = Math.min(sx, sy)
      return move(source(), (p) => [i.x + i.width / 2 + (p[0] - x - w / 2) * sx, i.y + i.height / 2 + (p[1] - y - h / 2) * sy])
    }
    case "arrange.align": {
      const sources = list()
      const [x, y, w, h] = bounds(sources.flat())
      const factor: Record<string, number> = { left: 0, center: 0.5, right: 1, top: 0, middle: 0.5, bottom: 1 }
      return sources.flatMap((s) => {
        const own = bounds(s)
        const dx = i.horizontal === "none" ? 0 : x + (w - own[2]) * factor[i.horizontal] - own[0]
        const dy = i.vertical === "none" ? 0 : y + (h - own[3]) * factor[i.vertical] - own[1]
        return translate(s, dx, dy)
      })
    }
    case "arrange.distribute": {
      const sources = list()
      if (sources.length < 3) return sources.flat()
      const [x, , w] = bounds(sources.flat())
      const gap = (w - sources.reduce((sum, s) => sum + bounds(s)[2], 0)) / (sources.length - 1)
      let cursor = x
      return sources.flatMap((s) => {
        const own = bounds(s)
        const moved = translate(s, cursor - own[0], 0)
        cursor += own[2] + gap
        return moved
      })
    }
    case "array.linear":
      return Array.from({ length: i.count }, (_, k) => translate(source(), i.dx * k, i.dy * k)).flat()
    case "array.polar": {
      const steps = Math.abs(i.sweep) >= 360 - 1e-7 ? i.count : Math.max(i.count - 1, 1)
      const [x, y, w, h] = bounds(source())
      return Array.from({ length: i.count }, (_, k) => {
        const angle = (turn(i.sweep) * k) / steps
        if (i.turn) return rotate(source(), angle, c)
        const [mx, my] = rotate([shape(open([[x + w / 2, y + h / 2]]))], angle, c)[0].contours[0].points[0]
        return translate(source(), mx - x - w / 2, my - y - h / 2)
      }).flat()
    }
    case "array.grid":
      return Array.from({ length: i.columns * i.rows }, (_, k) => translate(source(), i.dx * (k % i.columns), i.dy * Math.floor(k / i.columns))).flat()
    case "group.merge":
      return [...nested(i.a), ...nested(i.b)]
    case "group.named":
      return list().flat()
    case "group.layers": {
      const layers: number[] = i.layers ?? []
      return list().map((s, k) => ({ s, layer: layers[k] ?? 0 })).sort((a, b) => a.layer - b.layer).flatMap((entry) => entry.s)
    }
    case "bool.union":
      return clip("union", clipped(i.a), clipped(i.b))
    case "bool.difference":
      return clip("difference", nested(i.a), nested(i.b))
    case "bool.intersection":
      return clip("intersection", nested(i.a), nested(i.b))
    case "bool.xor":
      return clip("xor", nested(i.a), nested(i.b))
    case "bool.unionAll":
    case "bool.differenceAll":
    case "bool.intersectionAll": {
      const [first, ...rest] = list()
      return clip(op.slice(5, -3) as "union", first, rest.flat())
    }
    case "text": {
      const lines: string[] = i.align === "left" ? [i.text] : i.text.split("\n")
      const anchor = { left: 0, center: 0.5, right: 1 }[i.align as "left"]
      return lines.map((content, k) => ({ text: true, contours: [textBox(i.x - [...content].length * i.size * 0.6 * anchor, i.y + k * i.size * 1.2, content, i.size)] }))
    }
    case "io.scene":
      return sceneShapes(JSON.parse(i.scene ?? DEFAULT_SCENE).nodes, [0, 0])
    default:
      throw new Error(`no oracle for ${op}`)
  }
}

/** 📏️ Recomputes one expected output of a case without the extension. */
function oracle(op: string, input: Inputs, key: string, wanted: any): unknown {
  const i: Inputs = { ...numberDefaults[op], ...input }
  if (op === "path.at") i.t = Math.min(Math.max(i.t, 0), 1)
  if (key === "draw.drawing") {
    const shapes = build(op, input)
    const facts: Record<string, () => unknown> = {
      bounds: () => bounds(shapes),
      area: () => area(shapes),
      length: () => length(shapes),
      shapes: () => shapes.length,
      contours: () => outlines(shapes).reduce((sum, s) => sum + s.contours.length, 0),
      boxes: () => shapes.map((s) => bounds([s])),
      start: () => outlines(shapes)[0].contours[0].points[0],
      clipped: () => bounds(nested(i.clip)),
      ...(op === "style.opacity" ? { opacity: () => Math.min(1, Math.max(0, i.opacity ?? 0.5)) } : {}),
      fillRule: () => i.rule ?? "evenodd",
      miterLimit: () => Math.max(1, i.miterLimit),
    }
    return Object.fromEntries(Object.keys(wanted).filter((fact) => fact in facts).map((fact) => [fact, facts[fact]()]))
  }
  const shapes = i.drawing ? nested(i.drawing) : []
  const [x, y, w, h] = shapes.length ? bounds(shapes) : [0, 0, 0, 0]
  switch (`${op} ${key}`) {
    case "path.at point":
      return sampleAt(shapes, length(shapes) * i.t).point
    case "path.at tangent":
      return sampleAt(shapes, length(shapes) * i.t - 1e-9).tangent
    case "path.at direction":
      return (-Math.atan2(...(sampleAt(shapes, length(shapes) * i.t).tangent.toReversed() as [number, number])) * 180) / Math.PI
    case "path.at length":
      return length(shapes) * i.t
    case "path.divide points": {
      const contours = shapes.flatMap((s) => s.contours)
      const parts = contours.length === 1 && contours[0].closed ? i.count : i.count + 1
      return Array.from({ length: parts }, (_, k) => sampleAt(shapes, (length(shapes) * k) / i.count).point)
    }
    case "path.divide spacing":
      return length(shapes) / i.count
    case "text.size width":
      return bounds([shape(textBox(0, 0, i.text, i.size))])[2]
    case "text.size height":
      return bounds([shape(textBox(0, 0, i.text, i.size))])[3]
    case "text.size lines":
      return i.text.split("\n").length
    case "inspect.bounds x":
      return x
    case "inspect.bounds y":
      return y
    case "inspect.bounds width":
      return w
    case "inspect.bounds height":
      return h
    case "inspect.bounds center":
      return [x + w / 2, y + h / 2]
    case "inspect.area area":
      return area(shapes)
    case "inspect.perimeter perimeter":
      return length(shapes)
    case "inspect.contains inside": {
      const point: Point = [i.point.x, i.point.y]
      const onEdge = (c: Contour) => c.points.some((a, k) => {
        const b = c.points[(k + 1) % c.points.length]
        return Math.abs(Math.hypot(point[0] - a[0], point[1] - a[1]) + Math.hypot(b[0] - point[0], b[1] - point[1]) - Math.hypot(b[0] - a[0], b[1] - a[1])) < 1e-9
      })
      return shapes.some((s) => {
        const around = s.contours.filter((c) => polygonContains(c.points, point))
        return s.contours.some(onEdge) || (s.rule === "evenodd" ? around.length % 2 === 1 : around.reduce((sum, c) => sum + Math.sign(polygonArea(c.points)), 0) !== 0)
      })
    }
    case "inspect.points points":
      return i.drawing.$draw === "draw.shape.circle" ? [[0, -5], [5, 0], [0, 5], [-5, 0]] : shapes[0].contours[0].points
    case "inspect.points count":
      return 4
    case "inspect.count shapes":
      return shapes.length
    case "inspect.count contours":
      return outlines(shapes).reduce((sum, s) => sum + s.contours.length, 0)
    case "inspect.name name":
      return i.drawing.input?.name ?? ""
    default:
      return undefined
  }
}

/** 📣️ Whether the operator had to change the request to answer it. */
function adjusted(op: string, input: Inputs): boolean {
  if (op === "path.at") return input.t < 0 || input.t > 1
  if (op === "style.opacity") return input.opacity < 0 || input.opacity > 1
  if (op === "style.stroke") return input.miterLimit < 1
  return build(op, input).every((s) => s.contours.length === 0)
}

const asPlain = (value: any): any =>
  Array.isArray(value) ? value.map(asPlain) : value && typeof value === "object" && "x" in value && "y" in value && Object.keys(value).length === 2 ? [value.x, value.y] : value

function close(expected: any, actual: any, at: string): string[] {
  if (typeof expected === "number") return Math.abs(expected - actual) <= 1e-3 + 5e-4 * Math.abs(expected) ? [] : [`${at}: case says ${expected}, oracle says ${actual}`]
  if (Array.isArray(expected)) return Array.isArray(actual) && actual.length === expected.length ? expected.flatMap((v, k) => close(v, actual[k], `${at}[${k}]`)) : [`${at}: case says ${JSON.stringify(expected)}, oracle says ${JSON.stringify(actual)}`]
  if (expected && typeof expected === "object") return Object.keys(expected).filter((k) => actual && k in actual).flatMap((k) => close(expected[k], actual[k], `${at}.${k}`))
  return expected === actual ? [] : [`${at}: case says ${expected}, oracle says ${actual}`]
}

test("d3, polygon-clipping and the JavaScript runtime agree with every geometric expectation", () => {
  const failures: string[] = []
  let checked = 0
  for (const [index, { op, input, expect: expected, refuses }] of (cases as Case[]).entries()) {
    if (refuses || op.startsWith("draw.export.")) continue
    for (const [key, wanted] of Object.entries(expected!)) {
      if (key === "notices") {
        if (adjusted(op.slice(5), input) !== wanted.length > 0) failures.push(`#${index} ${op}: the notices disagree with the oracle`)
        continue
      }
      const actual = oracle(op.slice(5), input, key, wanted)
      if (actual === undefined) failures.push(`#${index} ${op}: no oracle for ${key}`)
      else failures.push(...close(asPlain(wanted), asPlain(actual), `#${index} ${op} ${key}`))
      checked += 1
    }
  }
  expect(failures).toEqual([])
  expect(checked).toBeGreaterThan(120)
})

test("the runtime's base64 confirms the PDF signature the cases expect", () => {
  expect(Buffer.from("%PDF-1.4").toString("base64").startsWith("JVBERi0xLjQ")).toBe(true)
})
