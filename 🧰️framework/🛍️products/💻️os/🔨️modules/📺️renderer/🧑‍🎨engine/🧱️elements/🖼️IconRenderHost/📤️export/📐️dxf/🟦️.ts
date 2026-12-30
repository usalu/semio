import { drawingColor, drawingNumber, drawingPath, drawingSheet, type DrawingElement, type DrawingPoint } from "../📖️drawing/🟦️.ts";

type Group = readonly [number, string | number];
type Clip = { readonly center: DrawingPoint; readonly radius: DrawingPoint };
type Style = { readonly layer: string; readonly stroke: string; readonly fill: string; readonly dashed: boolean; readonly clip?: Clip };

const midpoint = ([x, y]: DrawingPoint, [u, v]: DrawingPoint): DrawingPoint => [(x + u) / 2, (y + v) / 2];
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

function splitAtClip(
  a: DrawingPoint, control: DrawingPoint, b: DrawingPoint, clip: Clip,
  line: (from: DrawingPoint, to: DrawingPoint) => void,
  spline: (from: DrawingPoint, handle: DrawingPoint, to: DrawingPoint) => void,
  depth = 0,
): void {
  const [cx, cy] = clip.center, [rx, ry] = clip.radius;
  const x = [a[0], control[0], b[0]].map(value => (value - cx) / rx);
  const y = [a[1], control[1], b[1]].map(value => (value - cy) / ry);
  if (x.every((value, index) => value * value + y[index]! * y[index]! <= 1)) return spline(a, control, b);
  const nearest = (values: number[]): number => Math.max(Math.min(...values), 0, -Math.max(...values));
  if (nearest(x) ** 2 + nearest(y) ** 2 > 1) return;
  if (depth === 12) return line(a, b);
  const left = midpoint(a, control), right = midpoint(control, b), center = midpoint(left, right);
  splitAtClip(a, left, center, clip, line, spline, depth + 1);
  splitAtClip(center, right, b, clip, line, spline, depth + 1);
}

/** 📐️ Writes editable CAD contours in millimetres from the same drawing used for PDF. */
export function writeIconDxf(markup: string): Uint8Array {
  const { root, millimetres: [width, height], view: [x, y, columns, rows] } = drawingSheet(markup);
  const sx = width / columns, sy = height / rows;
  const layers = new Set(["0"]);
  const clips = new Map<string, Clip>();
  const entities: Group[] = [];
  let handle = 0x100;
  const coordinates = ([u, v]: DrawingPoint, offset = 0): Group[] => [
    [10 + offset, rounded((u - x) * sx)], [20 + offset, rounded((y + rows - v) * sy)], [30 + offset, 0],
  ];
  const entity = (type: string, subclass: string, style: Style): void => {
    const [red, green, blue] = drawingColor(style.stroke === "none" ? style.fill : style.stroke);
    const rgb = red * 65536 + green * 256 + blue;
    layers.add(style.layer);
    entities.push([0, type], [5, (handle++).toString(16).toUpperCase()], [100, "AcDbEntity"], [8, style.layer], [6, style.dashed ? "DASHED" : "CONTINUOUS"], [420, rgb], [100, subclass]);
  };
  const path = (data: string, style: Style): void => {
    if (style.stroke === "none" && style.fill === "none") return;
    const line = (from: DrawingPoint, to: DrawingPoint) => {
      if (from[0] === to[0] && from[1] === to[1]) return;
      const segment = clipLine(from, to, style.clip);
      if (!segment) return;
      entity("LINE", "AcDbLine", style);
      entities.push(...coordinates(segment[0]), ...coordinates(segment[1], 1));
    };
    const spline = (from: DrawingPoint, control: DrawingPoint, to: DrawingPoint) => {
      entity("SPLINE", "AcDbSpline", style);
      entities.push([210, 0], [220, 0], [230, 1], [70, 8], [71, 2], [72, 6], [73, 3], [74, 0],
        [40, 0], [40, 0], [40, 0], [40, 1], [40, 1], [40, 1], ...coordinates(from), ...coordinates(control), ...coordinates(to));
    };
    let from: DrawingPoint = [0, 0], start = from;
    for (const step of drawingPath(data)) {
      if (step.command === "M") from = start = step.to;
      else if (step.command === "L") {
        line(from, step.to);
        from = step.to;
      } else if (step.command === "Q") {
        if (style.clip) splitAtClip(from, step.control, step.to, style.clip, line, spline);
        else spline(from, step.control, step.to);
        from = step.to;
      } else {
        line(from, start);
        from = start;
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
    const layer = (own.id ?? inherited.layer).replace(/[<>/\\":;?*|=,\u0000-\u001f]/gu, "_").slice(0, 255) || "0";
    if (layer === "background") return;
    const style: Style = {
      layer, ...(clip === undefined ? {} : { clip }), stroke: own.stroke ?? inherited.stroke, fill: own.fill ?? inherited.fill,
      dashed: own["stroke-dasharray"] === undefined ? inherited.dashed : own["stroke-dasharray"] !== "none",
    };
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
  for (const child of root.children) draw(child, { layer: "0", stroke: "none", fill: "black", dashed: false });
  const nextHandle = (): string => (handle++).toString(16).toUpperCase();
  const lineTypes = nextHandle(), layerTable = nextHandle();
  const tables: Group[] = [
    [0, "SECTION"], [2, "TABLES"], [0, "TABLE"], [2, "LTYPE"], [5, lineTypes], [100, "AcDbSymbolTable"], [70, 2],
    [0, "LTYPE"], [5, nextHandle()], [330, lineTypes], [100, "AcDbSymbolTableRecord"], [100, "AcDbLinetypeTableRecord"], [2, "CONTINUOUS"], [70, 0], [3, "Solid line"], [72, 65], [73, 0], [40, 0],
    [0, "LTYPE"], [5, nextHandle()], [330, lineTypes], [100, "AcDbSymbolTableRecord"], [100, "AcDbLinetypeTableRecord"], [2, "DASHED"], [70, 0], [3, "Dashed line"], [72, 65], [73, 2], [40, 7], [49, 4], [74, 0], [49, -3], [74, 0],
    [0, "ENDTAB"], [0, "TABLE"], [2, "LAYER"], [5, layerTable], [100, "AcDbSymbolTable"], [70, layers.size],
  ];
  for (const name of layers) tables.push([0, "LAYER"], [5, nextHandle()], [330, layerTable], [100, "AcDbSymbolTableRecord"], [100, "AcDbLayerTableRecord"], [2, name], [70, 0], [62, 7], [6, "CONTINUOUS"]);
  tables.push([0, "ENDTAB"], [0, "ENDSEC"]);
  const header: Group[] = [
    [0, "SECTION"], [2, "HEADER"], [9, "$ACADVER"], [1, "AC1018"], [9, "$INSUNITS"], [70, 4],
    [9, "$HANDSEED"], [5, (handle + 1).toString(16).toUpperCase()], [0, "ENDSEC"],
  ];
  return new TextEncoder().encode([...header, ...tables, [0, "SECTION"], [2, "ENTITIES"], ...entities, [0, "ENDSEC"], [0, "EOF"]].map(([key, value]) => key + "\n" + value + "\n").join(""));
}
