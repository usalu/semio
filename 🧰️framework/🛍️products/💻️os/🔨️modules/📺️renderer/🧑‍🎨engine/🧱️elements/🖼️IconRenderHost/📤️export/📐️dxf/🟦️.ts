import { drawingColor, drawingNumber, drawingPath, drawingSheet, type DrawingElement, type DrawingPoint } from "../📖️drawing/🟦️.ts";

type Group = readonly [number, string | number];
type Clip = { readonly center: DrawingPoint; readonly radius: DrawingPoint };
type Style = { readonly layer: string; readonly stroke: string; readonly fill: string; readonly dash: readonly number[]; readonly clip?: Clip; readonly opacity: number; readonly fillOpacity: number; readonly strokeOpacity: number; readonly strokeWidth: number };

const rounded = (value: number): number => {
  if (!Number.isFinite(value)) throw new Error("DXF coordinate is outside the finite sheet");
  return Number(value.toFixed(7));
};

function clipLine(a: DrawingPoint, b: DrawingPoint, clip?: Clip): readonly [DrawingPoint, DrawingPoint] | undefined {
  if (!clip) return [a, b];
  const [cx, cy] = clip.center, [rx, ry] = clip.radius;
  const x = (a[0] - cx) / rx, y = (a[1] - cy) / ry;
  const dx = (b[0] - a[0]) / rx, dy = (b[1] - a[1]) / ry;
  const scale = dx * dx + dy * dy, projection = x * dx + y * dy;
  if (scale === 0) return undefined;
  const discriminant = projection * projection - scale * (x * x + y * y - 1);
  if (discriminant < 0) return undefined;
  const root = Math.sqrt(discriminant);
  const from = Math.max(0, (-projection - root) / scale), to = Math.min(1, (-projection + root) / scale);
  if (to <= from) return undefined;
  const at = (t: number): DrawingPoint => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
  return [at(from), at(to)];
}

/** 📐️ Writes editable CAD contours in millimetres from the same drawing used for PDF. */
export function writeIconDxf(markup: string): Uint8Array {
  const { root, millimetres: [width, height], view: [x, y, columns, rows] } = drawingSheet(markup);
  const sx = width / columns, sy = height / rows;
  const logicalLayers = new Set(["0"]);
  const clips = new Map<string, Clip>();
  const entities: Group[] = [];
  let handle = 0x100;
  const dashPatterns = new Map<string, { name: string; values: readonly number[] }>();
  const coordinates = ([u, v]: DrawingPoint, offset = 0): Group[] => [
    [10 + offset, rounded((u - x) * sx)], [20 + offset, rounded((y + rows - v) * sy)], [30 + offset, 0],
  ];
  const entity = (type: string, subclass: string, style: Style, fill = false): void => {
    const [red, green, blue] = drawingColor(fill ? style.fill : style.stroke);
    const rgb = red * 65536 + green * 256 + blue;
    logicalLayers.add(style.layer);
    const values = style.dash.map(value => rounded(value * (sx + sy) / 2));
    const key = values.join(",");
    let pattern = dashPatterns.get(key);
    if (!fill && values.length && !pattern) { pattern = { name: dashPatterns.size ? `DASHED${dashPatterns.size + 1}` : "DASHED", values }; dashPatterns.set(key, pattern); }
    entities.push([0, type], [5, (handle++).toString(16).toUpperCase()], [100, "AcDbEntity"], [8, style.layer], [6, !fill && pattern ? pattern.name : "Continuous"], ...(rgb === 0 && !fill ? [[62, 7] as Group] : [[420, rgb] as Group]), ...(style.opacity * (fill ? style.fillOpacity : style.strokeOpacity) < 1 ? [[440, 0x02000000 | Math.round(255 * style.opacity * (fill ? style.fillOpacity : style.strokeOpacity)) ] as Group] : []), [100, subclass]);
  };
  const clipPolygon = (polygon: readonly DrawingPoint[], boundary: readonly DrawingPoint[]): DrawingPoint[] => {
    let output = [...polygon];
    for (let i = 0; i < boundary.length && output.length; i++) {
      const a = boundary[i]!, b = boundary[(i + 1) % boundary.length]!;
      const cross = (p: DrawingPoint) => (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
      const input = output; output = [];
      let previous = input[input.length - 1]!, prior = cross(previous);
      for (const point of input) {
        const current = cross(point);
        if ((prior >= -1e-9) !== (current >= -1e-9)) {
          const t = prior / (prior - current);
          output.push([previous[0] + t * (point[0] - previous[0]), previous[1] + t * (point[1] - previous[1])]);
        }
        if (current >= -1e-9) output.push(point);
        previous = point; prior = current;
      }
    }
    return output;
  };
  const rectangle: DrawingPoint[] = [[x, y], [x + columns, y], [x + columns, y + rows], [x, y + rows]];
  const boundaries = (style: Style): readonly DrawingPoint[][] => style.clip ? [rectangle, Array.from({ length: 512 }, (_, index): DrawingPoint => {
    const angle = 2 * Math.PI * index / 512;
    return [style.clip!.center[0] + style.clip!.radius[0] * Math.cos(angle), style.clip!.center[1] + style.clip!.radius[1] * Math.sin(angle)];
  })] : [rectangle];
  const clipSegment = (a: DrawingPoint, b: DrawingPoint, style: Style): readonly [DrawingPoint, DrawingPoint] | undefined => {
    let from = 0, to = 1;
    for (const [origin, delta, low, high] of [[a[0], b[0] - a[0], x, x + columns], [a[1], b[1] - a[1], y, y + rows]] as const) {
      if (delta === 0) { if (origin < low || origin > high) return undefined; continue; }
      const first = (low - origin) / delta, last = (high - origin) / delta;
      from = Math.max(from, Math.min(first, last)); to = Math.min(to, Math.max(first, last));
      if (from > to) return undefined;
    }
    const at = (t: number): DrawingPoint => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
    return clipLine(at(from), at(to), style.clip);
  };
  const path = (data: string, style: Style): void => {
    const paths: { points: DrawingPoint[]; closed: boolean }[] = [];
    let current: { points: DrawingPoint[]; closed: boolean } | undefined;
    for (const step of drawingPath(data)) {
      if (step.command === "M") { const last = current?.points.at(-1); if (!current || current.closed || !last || last[0] !== step.to[0] || last[1] !== step.to[1]) { current = { points: [step.to], closed: false }; paths.push(current); } }
      else if (step.command === "Z") { if (current) current.closed = true; }
      else if (step.command === "L") current?.points.push(step.to);
      else if (step.command === "Q" && current) {
        const from = current.points[current.points.length - 1]!;
        for (let i = 1; i <= 16; i++) { const t = i / 16, u = 1 - t; current.points.push([u*u*from[0] + 2*u*t*step.control[0] + t*t*step.to[0], u*u*from[1] + 2*u*t*step.control[1] + t*t*step.to[1]]); }
      }
    }
    if (style.fill !== "none") {
      const loops = paths.map(p => boundaries(style).reduce((points, boundary) => clipPolygon(points, boundary), p.points)).filter(points => points.length >= 3);
      if (loops.length) {
        entity("HATCH", "AcDbHatch", style, true);
        entities.push([10, 0], [20, 0], [30, 0], [210, 0], [220, 0], [230, 1], [2, "SOLID"], [70, 1], [71, 0], [91, loops.length]);
        const contains = (loop: readonly DrawingPoint[], point: DrawingPoint): boolean => {
          let inside = false;
          for (let i = 0, j = loop.length - 1; i < loop.length; j = i++) {
            const a = loop[i]!, b = loop[j]!;
            if ((a[1] > point[1]) !== (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]) inside = !inside;
          }
          return inside;
        };
        for (const [index, points] of loops.entries()) {
          const depth = loops.reduce((count, other, otherIndex) => count + (otherIndex !== index && contains(other, points[0]!) ? 1 : 0), 0);
          entities.push([92, depth % 2 === 0 ? 3 : 2], [72, 0], [73, 1], [93, points.length]);
          for (const point of points) { const converted = coordinates(point); entities.push(converted[0]!, converted[1]!); }
          entities.push([97, 0]);
        }
        entities.push([75, 0], [76, 1], [98, 0]);
      }
    }
    if (style.stroke === "none") return;
    for (const path of paths) {
      const runs: DrawingPoint[][] = [];
      const count = path.points.length - 1 + (path.closed ? 1 : 0);
      for (let i = 0; i < count; i++) {
        const segment = clipSegment(path.points[i]!, path.points[(i + 1) % path.points.length]!, style);
        if (!segment) continue;
        const last = runs[runs.length - 1];
        if (last && Math.hypot(last[last.length - 1]![0] - segment[0][0], last[last.length - 1]![1] - segment[0][1]) < 1e-7) last.push(segment[1]);
        else runs.push([segment[0], segment[1]]);
      }
      for (const points of runs) {
        const closed = path.closed && runs.length === 1 && Math.hypot(points[0]![0] - points[points.length - 1]![0], points[0]![1] - points[points.length - 1]![1]) < 1e-7;
        if (closed) points.pop();
        entity("LWPOLYLINE", "AcDbPolyline", style);
        entities.push([90, points.length], [70, closed ? 1 : 0], [370, Math.round(style.strokeWidth * (sx + sy) * 50)]);
        for (const point of points) { const converted = coordinates(point); entities.push(converted[0]!, converted[1]!); }
      }
    }
  };
  const draw = (element: DrawingElement, inherited: Style): void => {
    const own = element.attributes;
    if (element.name === "defs") {
      for (const definition of element.children) {
        const bounds = definition.children[0]?.attributes;
        if (definition.name !== "clipPath" || !definition.attributes.id || definition.children.length !== 1 || definition.children[0]?.name !== "ellipse" || !bounds) {
          throw new Error("DXF export received an unsupported drawing definition");
        }
        const radius: DrawingPoint = [drawingNumber(bounds.rx), drawingNumber(bounds.ry)];
        if (radius.some(value => value <= 0)) throw new Error("DXF clipping needs positive radii");
        clips.set(definition.attributes.id, { center: [drawingNumber(bounds.cx), drawingNumber(bounds.cy)], radius });
      }
      return;
    }
    const clipId = /^url\(#([^)]+)\)$/u.exec(own["clip-path"] ?? "")?.[1];
    const clip = clipId ? clips.get(clipId) : inherited.clip;
    if ((own["clip-path"] && (!clipId || !clip)) || own.transform) throw new Error("DXF export received an unsupported drawing transform");
    const sectionNames: Record<string, string> = { background: "BACKGROUND", fills: "FILL", "section-fills": "CUT", "section-hatch": "CUT", "hidden-lines": "HIDDEN", "visible-lines": "VISIBLE", "outline-lines": "OUTLINE", "section-lines": "CUT" };
    const section = sectionNames[own.id ?? ""] ?? inherited.layer;
    const source = own["data-layer"]?.replace(/&(?:amp|lt|gt|quot|apos|#(?:x[0-9a-fA-F]+|[0-9]+));/gu, reference => {
      const named: Record<string, string> = { "&amp;": "&", "&lt;": "<", "&gt;": ">", "&quot;": "\"", "&apos;": "'" };
      if (named[reference] !== undefined) return named[reference];
      const value = reference.startsWith("&#x") ? parseInt(reference.slice(3, -1), 16) : parseInt(reference.slice(2, -1), 10);
      return value <= 0x10ffff && !(value >= 0xd800 && value <= 0xdfff) ? String.fromCodePoint(value) : reference;
    });
    const layer = source ? `${section}-${source}` : section;
    const style: Style = {
      layer, ...(clip === undefined ? {} : { clip }), stroke: own.stroke ?? inherited.stroke, fill: own.fill ?? inherited.fill,
      dash: own["stroke-dasharray"] === undefined ? inherited.dash : own["stroke-dasharray"] === "none" ? [] : own["stroke-dasharray"].trim().split(/[ ,]+/u).map(drawingNumber),
      opacity: inherited.opacity * (own.opacity === undefined ? 1 : drawingNumber(own.opacity)), fillOpacity: own["fill-opacity"] === undefined ? inherited.fillOpacity : drawingNumber(own["fill-opacity"]), strokeOpacity: own["stroke-opacity"] === undefined ? inherited.strokeOpacity : drawingNumber(own["stroke-opacity"]), strokeWidth: own["stroke-width"] === undefined ? inherited.strokeWidth : drawingNumber(own["stroke-width"]),
    };
    if (style.dash.some(value => value < 0) || (style.dash.length > 0 && style.dash.every(value => value === 0))) throw new Error("DXF export received an invalid dash pattern");
    switch (element.name) {
      case "g": for (const child of element.children) draw(child, style); return;
      case "path": path(own.d ?? "", style); return;
      case "rect": {
        const left = drawingNumber(own.x ?? "0"), top = drawingNumber(own.y ?? "0");
        const right = left + drawingNumber(own.width), bottom = top + drawingNumber(own.height);
        path("M" + left + "," + top + "L" + right + "," + top + "L" + right + "," + bottom + "L" + left + "," + bottom + "Z", style);
        return;
      }
      default: throw new Error("DXF export received an unsupported drawing element: " + element.name);
    }
  };
  for (const child of root.children) draw(child, { layer: "0", stroke: "none", fill: "black", dash: [], opacity: 1, fillOpacity: 1, strokeOpacity: 1, strokeWidth: 1 });
  const reserved = ["0", "BACKGROUND", "FILL", "CUT", "HIDDEN", "VISIBLE", "OUTLINE"];
  const names = new Map(reserved.map(name => [name, name]));
  const used = new Set(reserved.map(name => name.toLowerCase()));
  const clean = (name: string): string => name.replace(/[<>/\\":;?*|=,\u0000-\u001f]/gu, "_") || "0";
  const limit = (name: string, length: number): string => Array.from(name).slice(0, length).join("");
  const ordered = [...logicalLayers].filter(name => !names.has(name)).sort((a, b) => {
    const unchanged = (name: string) => clean(name) === name && Array.from(name).length <= 255;
    return Number(unchanged(b)) - Number(unchanged(a)) || (a < b ? -1 : a > b ? 1 : 0);
  });
  for (const logical of ordered) {
    const base = clean(logical);
    let name = limit(base, 255), suffix = 2;
    while (used.has(name.toLowerCase())) {
      const ending = `_${suffix++}`;
      name = limit(base, 255 - ending.length) + ending;
    }
    names.set(logical, name);
    used.add(name.toLowerCase());
  }
  for (let index = 0; index < entities.length; index++) {
    const group = entities[index]!;
    if (group[0] === 8) entities[index] = [8, names.get(String(group[1]))!];
  }
  const layers = new Set([...logicalLayers].map(name => names.get(name)!));
  const nextHandle = (): string => (handle++).toString(16).toUpperCase();
  const lineTypes = nextHandle(), layerTable = nextHandle();
  const tables: Group[] = [
    [0, "SECTION"], [2, "TABLES"], [0, "TABLE"], [2, "LTYPE"], [5, lineTypes], [100, "AcDbSymbolTable"], [70, 1 + dashPatterns.size],
    [0, "LTYPE"], [5, nextHandle()], [330, lineTypes], [100, "AcDbSymbolTableRecord"], [100, "AcDbLinetypeTableRecord"], [2, "Continuous"], [70, 0], [3, "Solid line"], [72, 65], [73, 0], [40, 0],
    ...[...dashPatterns.values()].flatMap(({ name, values }): Group[] => {
      const pattern = values.length % 2 ? [...values, ...values] : values;
      return [[0, "LTYPE"], [5, nextHandle()], [330, lineTypes], [100, "AcDbSymbolTableRecord"], [100, "AcDbLinetypeTableRecord"], [2, name], [70, 0], [3, "Dashed line"], [72, 65], [73, pattern.length], [40, rounded(pattern.reduce((sum, value) => sum + value, 0))], ...pattern.flatMap((value, index): Group[] => [[49, index % 2 ? -value : value], [74, 0]])];
    }),
    [0, "ENDTAB"], [0, "TABLE"], [2, "LAYER"], [5, layerTable], [100, "AcDbSymbolTable"], [70, layers.size],
  ];
  for (const name of layers) tables.push([0, "LAYER"], [5, nextHandle()], [330, layerTable], [100, "AcDbSymbolTableRecord"], [100, "AcDbLayerTableRecord"], [2, name], [70, 0], [62, name === "BACKGROUND" ? -7 : 7], [6, name === "HIDDEN" && dashPatterns.size ? "DASHED" : "Continuous"]);
  tables.push([0, "ENDTAB"], [0, "ENDSEC"]);
  const header: Group[] = [
    [0, "SECTION"], [2, "HEADER"], [9, "$ACADVER"], [1, "AC1021"], [9, "$INSUNITS"], [70, 4],
    [9, "$LIMMIN"], [10, 0], [20, 0], [9, "$LIMMAX"], [10, width], [20, height], [9, "$HANDSEED"], [5, (handle + 1).toString(16).toUpperCase()], [0, "ENDSEC"],
  ];
  return new TextEncoder().encode([...header, ...tables, [0, "SECTION"], [2, "ENTITIES"], ...entities, [0, "ENDSEC"], [0, "EOF"]].map(([key, value]) => key + "\n" + value + "\n").join(""));
}
