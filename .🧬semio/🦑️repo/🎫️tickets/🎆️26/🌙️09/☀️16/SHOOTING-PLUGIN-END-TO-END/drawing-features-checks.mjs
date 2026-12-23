/** 🧾️ Renderer-independent checks of exported drawings; every check returns its problems, none means a pass. */
import { Box3, Matrix4, Quaternion, Vector3 } from "three";

export const LINE_SECTIONS = ["hidden-lines", "visible-lines", "outline-lines"];
const SECTIONS = ["background", "fills", "section-fills", "section-hatch", ...LINE_SECTIONS, "section-lines"];
const INHERITED = ["fill", "fill-opacity", "opacity", "stroke", "stroke-width", "stroke-dasharray", "data-role"];
/** 🧲️ Below the 1/512 px within which the cleanup kernel merges, less the three decimal output rounding. */
const COLLINEAR_PX = 0.0015;
const OVERLAP_PX = 0.05;

const unescapeXml = text => text.replace(/&(amp|lt|gt|quot|apos|#\d+|#x[0-9a-f]+);/gi, (_, entity) =>
  ({ amp: "&", lt: "<", gt: ">", quot: "\"", apos: "'" })[entity] ?? String.fromCodePoint(Number(entity[1] === "x" ? "0" + entity.slice(1) : entity.slice(1))));

/** 🌳️ The element tree of a machine-written SVG. */
export function parseXml(text) {
  const root = { name: "#root", attributes: {}, children: [] };
  const open = [root];
  for (const [, closing, name, attributes, empty] of text.replace(/<\?[\s\S]*?\?>|<!--[\s\S]*?-->/g, "").matchAll(/<(\/?)([\w:-]+)((?:\s+[\w:-]+="[^"]*")*)\s*(\/?)>/g)) {
    if (closing) {
      if (open.pop().name !== name) throw new Error(`unbalanced </${name}>`);
      continue;
    }
    const node = { name, attributes: Object.fromEntries([...attributes.matchAll(/([\w:-]+)="([^"]*)"/g)].map(match => [match[1], unescapeXml(match[2])])), children: [] };
    open.at(-1).children.push(node);
    if (!empty) open.push(node);
  }
  if (open.length !== 1 || root.children[0]?.name !== "svg") throw new Error("not a complete SVG document");
  return root.children[0];
}

/** ✏️ The straight segments and every anchor or control point of path data. */
export function parsePath(data) {
  const tokens = data.match(/[a-z]|[-+]?(?:\d*\.\d+|\d+\.?\d*)(?:e[-+]?\d+)?/gi) ?? [];
  const arity = { m: 2, l: 2, h: 1, v: 1, c: 6, q: 4, a: 7, z: 0 };
  const segments = [], points = [];
  let command = "", x = 0, y = 0, startX = 0, startY = 0, index = 0;
  while (index < tokens.length) {
    if (/^[a-z]$/i.test(tokens[index])) command = tokens[index++];
    const kind = command.toLowerCase(), relative = command === kind;
    if (!(kind in arity)) throw new Error(`unsupported path command ${command}`);
    const values = tokens.slice(index, index + arity[kind]).map(Number);
    if (values.length !== arity[kind] || values.some(value => !Number.isFinite(value))) throw new Error(`broken path data ${data.slice(0, 80)}`);
    index += arity[kind];
    let nextX = x, nextY = y;
    if (kind === "z") { nextX = startX; nextY = startY; }
    else if (kind === "h") nextX = relative ? x + values[0] : values[0];
    else if (kind === "v") nextY = relative ? y + values[0] : values[0];
    else {
      nextX = values.at(-2) + (relative ? x : 0);
      nextY = values.at(-1) + (relative ? y : 0);
      if (kind === "c" || kind === "q") for (let at = 0; at < values.length - 2; at += 2) points.push([values[at] + (relative ? x : 0), values[at + 1] + (relative ? y : 0)]);
    }
    if (["l", "h", "v", "z"].includes(kind)) segments.push([x, y, nextX, nextY]);
    x = nextX; y = nextY;
    if (kind === "m") { startX = x; startY = y; command = relative ? "l" : "L"; }
    if (kind === "z") command = "";
    points.push([x, y]);
  }
  return { segments, points };
}

/** 🗺️ A drawing by section, with every path carrying its layer and inherited paint. */
export function analyseSvg(text) {
  const svg = parseXml(text);
  const sections = {};
  const order = [];
  const walk = (node, section, layer, inherited) => {
    const paint = { ...inherited };
    for (const name of INHERITED) if (node.attributes[name] !== undefined) paint[name] = node.attributes[name];
    if (node.name === "g" && node.attributes["inkscape:groupmode"] === "layer") {
      layer = node.attributes["data-layer"];
      section.groups.push({ id: node.attributes.id, label: node.attributes["inkscape:label"], layer });
    }
    if (node.name === "path") section.paths.push({ ...paint, d: node.attributes.d, layer: layer ?? "", ...parsePath(node.attributes.d) });
    for (const child of node.children) walk(child, section, layer, paint);
  };
  for (const child of svg.children) {
    const id = child.attributes.id;
    if (!SECTIONS.includes(id)) continue;
    order.push(id);
    sections[id] = { groups: [], paths: [], children: child.children };
    walk(child, sections[id], undefined, {});
  }
  const viewBox = (svg.attributes.viewBox ?? "").split(/[\s,]+/).map(Number);
  return { width: svg.attributes.width, height: svg.attributes.height, viewBox, sections, order, ids: [...text.matchAll(/\sid="([^"]*)"/g)].map(match => match[1]) };
}

/** 🗂️ Layers are named groups, their names are exactly `expected`, and ids are unique. */
export function checkLayerGroups(drawing, expected) {
  const problems = [], seen = new Set();
  const repeated = drawing.ids.filter((id, index) => drawing.ids.indexOf(id) !== index);
  if (repeated.length) problems.push(`repeated ids ${[...new Set(repeated)].join(", ")}`);
  const expectedOrder = SECTIONS.filter(id => drawing.order.includes(id));
  if (drawing.order.join() !== expectedOrder.join()) problems.push(`sections out of order: ${drawing.order.join(", ")}`);
  for (const [name, section] of Object.entries(drawing.sections)) {
    if (name === "background") continue;
    const here = new Set();
    for (const group of section.groups) {
      if (!group.label || group.label !== group.layer) problems.push(`${name}: group ${group.id} labels ${group.label} but holds ${group.layer}`);
      if (!group.id) problems.push(`${name}: layer ${group.layer} has no id`);
      if (here.has(group.layer)) problems.push(`${name}: two groups for layer ${group.layer}`);
      here.add(group.layer);
      seen.add(group.layer);
    }
    const loose = section.paths.filter(path => path.layer === "").length;
    if (loose && expected.length) problems.push(`${name}: ${loose} paths outside a layer group`);
  }
  for (const layer of expected) if (!seen.has(layer)) problems.push(`layer ${layer} is missing`);
  for (const layer of seen) if (!expected.includes(layer)) problems.push(`unexpected layer ${layer}`);
  return problems;
}

/** 🎨️ One path per layer, colour and opacity among the fills; seam backings do not count. */
export function checkFillRegions(drawing) {
  const count = new Map(), problems = [];
  const paths = drawing.sections.fills?.paths.filter(path => path["data-role"] !== "backing") ?? [];
  if (!paths.length) return ["no fill region at all"];
  for (const path of paths) {
    const key = `${path.layer} ${(path.fill ?? "").toLowerCase()} ${path["fill-opacity"] ?? path.opacity ?? "1"}`;
    count.set(key, (count.get(key) ?? 0) + 1);
  }
  for (const [key, paint] of count) if (paint > 1) problems.push(`${paint} fill paths for layer and colour ${key}`);
  return problems;
}

/** 📏️ No two straight line pieces lie on each other, within and across layers and line classes. */
export function checkLineOverlap(drawing, sections = LINE_SECTIONS) {
  const lines = [];
  for (const name of sections) for (const path of drawing.sections[name]?.paths ?? []) {
    for (const [x0, y0, x1, y1] of path.segments) {
      const length = Math.hypot(x1 - x0, y1 - y0);
      if (length > OVERLAP_PX) lines.push({ x0, y0, x1, y1, length, low: Math.min(x0, x1), high: Math.max(x0, x1), name: `${name}/${path.layer}` });
    }
  }
  if (!lines.length) return [`no straight line in ${sections.join(", ")}`];
  lines.sort((a, b) => a.low - b.low);
  let found = 0, example = "";
  for (let first = 0; first < lines.length; first++) {
    for (let second = first + 1; second < lines.length && lines[second].low <= lines[first].high + COLLINEAR_PX; second++) {
      const [a, b] = lines[first].length >= lines[second].length ? [lines[first], lines[second]] : [lines[second], lines[first]];
      const ux = (a.x1 - a.x0) / a.length, uy = (a.y1 - a.y0) / a.length;
      if (Math.abs((b.x0 - a.x0) * uy - (b.y0 - a.y0) * ux) > COLLINEAR_PX || Math.abs((b.x1 - a.x0) * uy - (b.y1 - a.y0) * ux) > COLLINEAR_PX) continue;
      const from = (b.x0 - a.x0) * ux + (b.y0 - a.y0) * uy, to = (b.x1 - a.x0) * ux + (b.y1 - a.y0) * uy;
      const overlap = Math.min(a.length, Math.max(from, to)) - Math.max(0, Math.min(from, to));
      if (overlap <= OVERLAP_PX) continue;
      found++;
      example ||= `${a.name} and ${b.name} share ${overlap.toFixed(2)} px near ${b.x0},${b.y0}`;
    }
  }
  return found ? [`${found} overlapping collinear line pieces, first: ${example}`] : [];
}

/** 📐️ Millimetre size from pixels and resolution, with the pixel viewBox centred on the origin. */
export function checkPhysicalSize(drawing, { width, height, resolution = 96 }) {
  const problems = [];
  for (const [name, text, pixels] of [["width", drawing.width, width], ["height", drawing.height, height]]) {
    const millimetres = pixels / resolution * 25.4;
    if (!/^[\d.]+mm$/.test(text ?? "")) problems.push(`${name} is ${text}, not millimetres`);
    else if (Math.abs(parseFloat(text) - millimetres) > 0.01) problems.push(`${name} is ${text}, expected ${millimetres.toFixed(3)}mm`);
  }
  const box = [-width / 2, -height / 2, width, height];
  if (drawing.viewBox.length !== 4 || box.some((value, index) => Math.abs(drawing.viewBox[index] - value) > 1e-6)) problems.push(`viewBox is ${drawing.viewBox.join(" ")}, expected ${box.join(" ")}`);
  return problems;
}

/** 🔲️ The pixel box of everything drawn except the background. */
export function drawingBounds(drawing) {
  const box = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [name, section] of Object.entries(drawing.sections)) {
    if (name === "background") continue;
    for (const path of section.paths) for (const [x, y] of path.points) {
      box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y); box[2] = Math.max(box[2], x); box[3] = Math.max(box[3], y);
    }
  }
  return { width: box[2] - box[0], height: box[3] - box[1] };
}

/** ⚖️ A parallel view at 1:`scale` draws `metres` of model as `metres * 1000 / scale` millimetres. */
export function checkScaledExtent(drawing, { metres, scale, resolution = 96 }) {
  const bounds = drawingBounds(drawing);
  return [["width", bounds.width, metres[0]], ["height", bounds.height, metres[1]]].flatMap(([name, pixels, model]) => {
    const measured = pixels / resolution * 25.4, expected = model * 1000 / scale;
    return Math.abs(measured - expected) <= Math.max(0.3, expected * 0.005) ? [] : [`drawn ${name} ${measured.toFixed(2)} mm, expected ${expected.toFixed(2)} mm`];
  });
}

/** 🔪️ The cut has its cap or hatch in `ink`, heavy outlines, and 45 degree hatch lines. */
export function checkSectionCut(drawing, { hatch, ink }) {
  const problems = [], colour = ink.toLowerCase();
  if (!drawing.sections["section-lines"]?.paths.some(path => path.segments.length)) problems.push("no section outline");
  const caps = drawing.sections["section-fills"]?.paths ?? [], lines = drawing.sections["section-hatch"]?.paths ?? [];
  if (hatch === "solid") {
    if (!caps.some(path => path.fill?.toLowerCase() === colour)) problems.push(`no cut region filled ${ink}: ${[...new Set(caps.map(path => path.fill))].join(", ")}`);
  } else {
    if (!caps.length) problems.push("no cut region");
    if (!lines.length) problems.push("no hatch");
    else if (!lines.every(path => path.stroke?.toLowerCase() === colour)) problems.push(`hatch ink is not ${ink}: ${[...new Set(lines.map(path => path.stroke))].join(", ")}`);
    const segments = lines.flatMap(path => path.segments).filter(([x0, y0, x1, y1]) => Math.hypot(x1 - x0, y1 - y0) > 1);
    const slanted = segments.filter(([x0, y0, x1, y1]) => Math.abs(Math.abs(x1 - x0) - Math.abs(y1 - y0)) < 0.01);
    if (segments.length && slanted.length !== segments.length) problems.push(`${segments.length - slanted.length} of ${segments.length} hatch lines are not at 45 degrees`);
  }
  return problems;
}

/** 🔳️ The SVG with its millimetre size replaced by the viewBox pixels, so that rasterizers draw it at the shot's size. */
export function pixelSized(text) {
  const [, , width, height] = parseXml(text).attributes.viewBox.split(/[\s,]+/);
  return text.replace(/(<svg\b[^>]*?\s)width="[\d.]+(?:mm)?" height="[\d.]+(?:mm)?"/, `$1width="${width}" height="${height}"`);
}

/** 🖼️ Size and `pHYs` of a PNG. */
export function readPng(bytes) {
  if (bytes.subarray(0, 8).toString("hex") !== "89504e470d0a1a0a") throw new Error("not a PNG");
  const info = {};
  for (let offset = 8; offset + 8 <= bytes.length; offset += bytes.readUInt32BE(offset) + 12) {
    const type = bytes.toString("latin1", offset + 4, offset + 8), at = offset + 8;
    if (type === "IHDR") { info.width = bytes.readUInt32BE(at); info.height = bytes.readUInt32BE(at + 4); }
    if (type === "pHYs") info.density = { x: bytes.readUInt32BE(at), y: bytes.readUInt32BE(at + 4), unit: bytes[at + 8] };
  }
  return info;
}

/** 🖨️ Pixel size, resolution, and content: `rgba` holds the decoded pixels. */
export function checkPng(bytes, rgba, { width, height, resolution }) {
  const info = readPng(bytes), problems = [], perMetre = Math.round(resolution / 0.0254);
  if (info.width !== width || info.height !== height) problems.push(`${info.width}x${info.height} px, expected ${width}x${height}`);
  if (!info.density) problems.push("no pHYs chunk");
  else if (info.density.unit !== 1 || Math.abs(info.density.x - perMetre) > 1 || Math.abs(info.density.y - perMetre) > 1) problems.push(`pHYs ${info.density.x}x${info.density.y} unit ${info.density.unit}, expected ${perMetre} per metre`);
  const colours = new Map();
  for (let offset = 0; offset < rgba.length; offset += 4) {
    const colour = rgba[offset + 3] === 0 ? 0 : rgba.readUInt32BE(offset);
    colours.set(colour, (colours.get(colour) ?? 0) + 1);
  }
  const ink = rgba.length / 4 - Math.max(...colours.values());
  if (ink < rgba.length / 4 * 0.001) problems.push(`the image is empty: ${ink} pixels differ from the most common colour`);
  return problems;
}

/** 📦️ World extents in metres (Z up) and authored layer names of a GLB. */
export function modelFacts(bytes) {
  const json = JSON.parse(bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString("utf8")), binary = 28 + bytes.readUInt32LE(12);
  const box = new Box3(), layers = new Set();
  const visit = (index, parent, inherited) => {
    const node = json.nodes[index];
    const local = node.matrix ? new Matrix4().fromArray(node.matrix) : new Matrix4().compose(new Vector3(...(node.translation ?? [0, 0, 0])), new Quaternion(...(node.rotation ?? [0, 0, 0, 1])), new Vector3(...(node.scale ?? [1, 1, 1])));
    const world = parent.clone().multiply(local);
    const layer = node.extras?.layer || inherited;
    if (node.mesh !== undefined && layer) layers.add(layer);
    for (const primitive of node.mesh === undefined ? [] : json.meshes[node.mesh].primitives) {
      const accessor = json.accessors[primitive.attributes.POSITION], view = json.bufferViews[accessor.bufferView];
      if (accessor.componentType !== 5126) throw new Error("positions are not float32");
      const start = binary + (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0), stride = view.byteStride ?? 12;
      for (let vertex = 0; vertex < accessor.count; vertex++) box.expandByPoint(new Vector3(...[0, 4, 8].map(at => bytes.readFloatLE(start + vertex * stride + at))).applyMatrix4(world));
    }
    for (const child of node.children ?? []) visit(child, world, layer);
  };
  for (const index of json.scenes[json.scene ?? 0].nodes) visit(index, new Matrix4().makeRotationX(Math.PI / 2), "");
  return { size: box.getSize(new Vector3()).toArray(), min: box.min.toArray(), layers: [...layers] };
}
