// 🔬️ Checks the Rust exporter against three.js: flat and shaded fills rasterized with sharp against a z-buffer on three.js
// cameras and colours, and every line class against three.js ray casts.
// usage: node clean-drawing-raster-oracle.mjs <repo> <directory holding {case}.svg, {case}.flat.svg and {case}.shade.svg>
//        [case file, default the shared fixture] [name suffix of the cases to check] [subsamples]
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";

const [repo, output, path, suffix = "", subsamples = "8"] = process.argv.slice(2);
const require = createRequire(join(repo, "package.json"));
const sharp = require("sharp");
const THREE = require("three");
const fixture = JSON.parse(readFileSync(path ?? join(repo, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🧪️tests/🧫️fixtures/🖋️clean-drawing/🔣️.json"), "utf8"));
const SUBSAMPLES = Number(subsamples);
const rgb = (hex) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));

function sphere({ segments, rings, radius, color }) {
  const positions = [[0, 0, radius]];
  for (let k = 1; k < rings; k += 1) {
    for (let j = 0; j < segments; j += 1) {
      const t = (Math.PI * k) / rings;
      const p = (2 * Math.PI * j) / segments;
      positions.push([radius * Math.sin(t) * Math.cos(p), radius * Math.sin(t) * Math.sin(p), radius * Math.cos(t)]);
    }
  }
  positions.push([0, 0, -radius]);
  const at = (k, j) => 1 + (k - 1) * segments + (j % segments);
  const indices = [];
  for (let j = 0; j < segments; j += 1) {
    indices.push(0, at(1, j), at(1, j + 1));
    for (let k = 1; k < rings - 1; k += 1) indices.push(at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j), at(k + 1, j + 1), at(k, j + 1));
    indices.push(at(rings - 1, j), positions.length - 1, at(rings - 1, j + 1));
  }
  return [{ layer: "", color, opacity: 1, doubleSided: false, positions, indices }];
}

function camera(spec, width, height) {
  const eye = spec.projection === "perspective"
    ? new THREE.PerspectiveCamera(spec.fov, width / height, 0.01, 1000)
    : new THREE.OrthographicCamera(-width / 2, width / 2, height / 2, -height / 2, 0.01, 1000);
  eye.zoom = spec.zoom;
  eye.position.fromArray(spec.position);
  eye.up.fromArray(spec.up);
  eye.lookAt(new THREE.Vector3().fromArray(spec.target));
  eye.updateProjectionMatrix();
  eye.updateMatrixWorld();
  return eye;
}

/** 💡️ The paint of one facet: linear Lambert light in three.js colours, returned as sRGB bytes. */
function shade(hex, request, style, normal, emissive = [0, 0, 0]) {
  const { drawing, lights } = request;
  const albedo = typeof hex === "string" ? new THREE.Color(hex) : new THREE.Color().setRGB(...hex);
  if (style !== "flat") {
    const azimuth = THREE.MathUtils.degToRad(lights.sunAzimuth);
    const elevation = THREE.MathUtils.degToRad(lights.sunElevation);
    const sun = new THREE.Vector3(Math.cos(elevation) * Math.cos(azimuth), Math.cos(elevation) * Math.sin(azimuth), Math.sin(elevation));
    let amount = Math.max(0, normal.dot(sun));
    if (style === "tones") {
      const steps = (drawing.fillTones ?? 3) - 1;
      amount = Math.round(amount * steps) / steps;
    }
    const light = new THREE.Color(lights.ambientColor).multiplyScalar(lights.ambientIntensity).add(new THREE.Color(lights.sunColor).multiplyScalar(lights.sunIntensity * amount));
    albedo.multiply(light).add(new THREE.Color().setRGB(...emissive));
  }
  return rgb(`#${albedo.getHexString()}`);
}

const layerMapping = (request, layer) => (request.drawing.layerMappings ?? []).find((entry) => entry.source === layer);
const parts = (mesh) => (fixture.meshes[mesh].generator ? sphere(fixture.meshes[mesh]) : fixture.meshes[mesh].primitives);

function reference({ mesh, request }, style) {
  const { width, height, drawing } = request;
  const eye = camera(request.camera, width, height);
  const faces = [];
  for (const part of parts(mesh)) {
    const mapping = layerMapping(request, part.layer);
    if (mapping?.visible === false || drawing.fill === false) continue;
    for (let index = 0; index < part.indices.length; index += 3) {
      const points = part.indices.slice(index, index + 3).map((vertex) => new THREE.Vector3().fromArray(part.positions[vertex]).project(eye)).map((p) => [((p.x + 1) / 2) * width, ((1 - p.y) / 2) * height, p.z]);
      const [a, b, c] = points;
      const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
      if (area === 0 || (area > 0 && !part.doubleSided)) continue;
      const [p0, p1, p2] = part.indices.slice(index, index + 3).map((vertex) => new THREE.Vector3().fromArray(part.positions[vertex]));
      const normal = new THREE.Triangle(p0, p1, p2).getNormal(new THREE.Vector3()).multiplyScalar(area > 0 ? -1 : 1);
      faces.push({ points, area, color: mapping?.fillColor ? rgb(mapping.fillColor) : shade(part.color, request, style, normal, part.emissive), opacity: part.opacity });
    }
  }
  const [columns, rows] = [width * SUBSAMPLES, height * SUBSAMPLES];
  const nearest = new Array(columns * rows).fill(null);
  const sheets = new Map();
  const clip = request.shape === "ellipse";
  const depths = faces.flatMap((face) => face.points.map((point) => point[2]));
  const tie = (Math.max(...depths) - Math.min(...depths)) * 2 ** -20;
  for (const face of faces) {
    const range = (axis, limit) => {
      const values = face.points.map((point) => point[axis] * SUBSAMPLES);
      return [Math.max(0, Math.floor(Math.min(...values))), Math.min(limit - 1, Math.ceil(Math.max(...values)))];
    };
    const [left, right] = range(0, columns);
    const [top, bottom] = range(1, rows);
    for (let y = top; y <= bottom; y += 1) {
      for (let x = left; x <= right; x += 1) {
        const [px, py] = [(x + 0.5) / SUBSAMPLES, (y + 0.5) / SUBSAMPLES];
        const weights = [0, 1, 2].map((corner) => {
          const a = face.points[(corner + 1) % 3];
          const b = face.points[(corner + 2) % 3];
          return ((b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])) / face.area;
        });
        if (weights.some((weight) => weight < 0)) continue;
        const depth = weights.reduce((sum, weight, corner) => sum + weight * face.points[corner][2], 0);
        const at = y * columns + x;
        if (face.opacity < 1) sheets.set(at, [...(sheets.get(at) ?? []), { depth, face }]);
        else if (!nearest[at] || depth < nearest[at].depth - tie) nearest[at] = { depth, face };
      }
    }
  }
  return nearest.map((front, at) => {
    const [px, py] = [((at % columns) + 0.5) / SUBSAMPLES, (Math.floor(at / columns) + 0.5) / SUBSAMPLES];
    if (clip && ((px - width / 2) / (width / 2)) ** 2 + ((py - height / 2) / (height / 2)) ** 2 > 1) return "0,0,0,0";
    let out = front ? [...front.face.color, 1] : [0, 0, 0, 0];
    for (const { face, depth } of (sheets.get(at) ?? []).sort((a, b) => b.depth - a.depth)) {
      if (front && depth > front.depth) continue;
      const alpha = face.opacity + out[3] * (1 - face.opacity);
      out = [...[0, 1, 2].map((channel) => (face.color[channel] * face.opacity + out[channel] * out[3] * (1 - face.opacity)) / alpha), alpha];
    }
    return [out[0], out[1], out[2], out[3] * 255].map(Math.round).join(",");
  });
}

/** 🔲️ The one value of every subsample in a pixel and its neighbours, or null where the reference has an edge. */
function uniform(samples, width, x, y) {
  const columns = width * SUBSAMPLES;
  const value = samples[y * SUBSAMPLES * columns + x * SUBSAMPLES];
  for (let row = (y - 1) * SUBSAMPLES; row < (y + 2) * SUBSAMPLES; row += 1) {
    for (let column = (x - 1) * SUBSAMPLES; column < (x + 2) * SUBSAMPLES; column += 1) if (samples[row * columns + column] !== value) return null;
  }
  return value;
}

const SPACING = 0.5;
const REACH = 0.9;
const ALONG = 1.5;

/** 📐️ Segments where triangles of different primitives cross, from three.js planes. */
function crossings(triangles) {
  const segments = [];
  const hit = new THREE.Vector3();
  const plane = new THREE.Plane();
  for (let i = 0; i < triangles.length; i += 1) {
    for (let j = i + 1; j < triangles.length; j += 1) {
      const [a, b] = [triangles[i], triangles[j]];
      if (a.part === b.part || !a.box.intersectsBox(b.box)) continue;
      const found = [];
      for (const [edges, face] of [[a.triangle, b.triangle], [b.triangle, a.triangle]]) {
        face.getPlane(plane);
        const corners = [edges.a, edges.b, edges.c];
        for (let k = 0; k < 3; k += 1) {
          const line = new THREE.Line3(corners[k], corners[(k + 1) % 3]);
          if (plane.intersectLine(line, hit) && face.containsPoint(hit) && !found.some((other) => other.distanceTo(hit) < 1e-6)) found.push(hit.clone());
        }
      }
      for (let k = 1; k < found.length; k += 1) segments.push([found[0], found[k]]);
    }
  }
  return segments;
}

/** 🧵️ The edges a drawing may show and the triangles that hide them. */
function scene({ mesh, request }) {
  const { width, height, drawing } = request;
  const eye = camera(request.camera, width, height);
  const towards = new THREE.Vector3().fromArray(request.camera.position).sub(new THREE.Vector3().fromArray(request.camera.target)).normalize();
  const triangles = [];
  const occluders = new THREE.Group();
  const edges = new Map();
  parts(mesh).forEach((part, index) => {
    if (layerMapping(request, part.layer)?.visible === false) return;
    const positions = [];
    for (let at = 0; at < part.indices.length; at += 3) {
      const corners = part.indices.slice(at, at + 3).map((vertex) => new THREE.Vector3().fromArray(part.positions[vertex]));
      const triangle = new THREE.Triangle(...corners);
      const normal = triangle.getNormal(new THREE.Vector3());
      const front = normal.dot(request.camera.projection === "perspective" ? eye.position.clone().sub(corners[0]) : towards) > 1e-9;
      triangles.push({ part: index, triangle, box: new THREE.Box3().setFromPoints(corners).expandByScalar(1e-6) });
      if (part.opacity >= 1) positions.push(...corners.flatMap((corner) => corner.toArray()));
      for (let k = 0; k < 3; k += 1) {
        const ends = [corners[k], corners[(k + 1) % 3]];
        const key = [part.node ?? 0, ...ends.map((end) => end.toArray().map((value) => value.toFixed(6)).join()).sort()].join("|");
        if (!edges.has(key)) edges.set(key, { ends, faces: [] });
        edges.get(key).faces.push({ normal, front });
      }
    }
    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    occluders.add(new THREE.Mesh(geometry, new THREE.MeshBasicMaterial({ side: part.doubleSided ? THREE.DoubleSide : THREE.FrontSide })));
  });
  occluders.updateMatrixWorld(true);
  const segments = [...edges.values()]
    .filter(({ faces }) => faces.length !== 2 || faces[0].front !== faces[1].front || THREE.MathUtils.radToDeg(faces[0].normal.angleTo(faces[1].normal)) > (drawing.creaseAngle ?? 30))
    .map(({ ends }) => ends);
  if (drawing.intersectionLines !== false) segments.push(...crossings(triangles));
  segments.push(...(fixture.meshes[mesh].lines ?? []).filter((line) => layerMapping(request, line.layer)?.visible !== false).map((line) => line.points.map((point) => new THREE.Vector3().fromArray(point))));
  return { eye, towards, segments, occluders, width, height, perspective: request.camera.projection === "perspective" };
}

const raycaster = new THREE.Raycaster();

function blocked({ eye, towards, occluders, perspective }, point, margin) {
  const origin = perspective ? eye.position.clone() : point.clone().addScaledVector(towards, 100);
  const distance = origin.distanceTo(point);
  raycaster.set(origin, point.clone().sub(origin).normalize());
  return raycaster.intersectObject(occluders, true).some((hit) => hit.distance < distance - margin);
}

function screen({ eye, width, height }, point) {
  const projected = point.clone().project(eye);
  return [(projected.x * width) / 2, (-projected.y * height) / 2];
}

/** 🎯️ Samples of the candidate edges with what three.js sees of each: surely visible, surely hidden or in between. */
function candidates(view) {
  const samples = [];
  for (const [a, b] of view.segments) {
    const length = Math.hypot(...screen(view, a).map((value, axis) => value - screen(view, b)[axis]));
    const count = Math.max(1, Math.ceil(length / SPACING));
    for (let index = 0; index <= count; index += 1) {
      const t = index / count;
      const probes = [-ALONG, 0, ALONG].map((offset) => a.clone().lerp(b, Math.min(1, Math.max(0, t + offset / Math.max(length, 1e-9)))).lerp(a.clone().add(b).multiplyScalar(0.5), 0.002));
      const states = probes.map((probe) => blocked(view, probe, 1e-4));
      samples.push({ at: screen(view, a.clone().lerp(b, t)), visible: states.every((state) => !state), hidden: states.every((state) => state), inner: t * length > ALONG && (1 - t) * length > ALONG });
    }
  }
  return samples;
}

function drawn(markup) {
  const classes = {};
  for (const [, name, body] of markup.matchAll(/<g id="(hidden|visible|outline)-lines"[^>]*>(.*?)(?=<g id="[a-z]+-lines"|<\/svg>)/gs)) {
    const samples = (classes[name] ??= []);
    for (const [, data] of body.matchAll(/ d="([^"]*)"/g)) {
      for (const subpath of data.split("M").slice(1)) {
        const points = subpath.replace("Z", "").split("L").map((point) => point.split(",").map(Number));
        if (subpath.endsWith("Z")) points.push(points[0]);
        for (let index = 1; index < points.length; index += 1) {
          const [a, b] = [points[index - 1], points[index]];
          const count = Math.max(1, Math.ceil(Math.hypot(b[0] - a[0], b[1] - a[1]) / SPACING));
          for (let step = 0; step < count; step += 1) samples.push([a[0] + ((b[0] - a[0]) * (step + 0.5)) / count, a[1] + ((b[1] - a[1]) * (step + 0.5)) / count]);
        }
      }
    }
  }
  return classes;
}

const near = (samples, point) => samples.some((other) => Math.abs(other[0] - point[0]) < REACH && Math.abs(other[1] - point[1]) < REACH);

function lines(entry) {
  const view = scene(entry);
  const reference = candidates(view);
  const classes = drawn(readFileSync(join(output, `${entry.name}.svg`), "utf8"));
  const { drawing } = entry.request;
  const solid = [...(classes.visible ?? []), ...(classes.outline ?? [])];
  const every = [...solid, ...(classes.hidden ?? [])];
  const enabled = drawing.visibleLines !== false;
  const inside = ([x, y]) => Math.abs(x) < view.width / 2 - 1 && Math.abs(y) < view.height / 2 - 1;
  const missing = reference.filter((sample) => sample.inner && inside(sample.at) && ((enabled && sample.visible && !near(solid, sample.at)) || (drawing.hiddenLines && sample.hidden && !near(every, sample.at))));
  const where = (points, state) => points.filter((point) => !reference.some((sample) => !sample[state] && Math.abs(sample.at[0] - point[0]) < REACH && Math.abs(sample.at[1] - point[1]) < REACH));
  const wrong = [...where(solid, "hidden"), ...where(classes.hidden ?? [], "visible")];
  return { samples: every.length, expected: reference.length, missing: missing.length, wrong: wrong.length, examples: [...missing.slice(0, 3).map((sample) => `missing ${sample.at.map((value) => value.toFixed(1))}`), ...wrong.slice(0, 3).map((point) => `wrong ${point.map((value) => value.toFixed(1))}`)] };
}

async function compare(entry, variant, style) {
  const { width, height } = entry.request;
  const { data, info } = await sharp(join(output, `${entry.name}.${variant}.svg`)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  if (info.width !== width || info.height !== height) throw new Error(`${entry.name}: ${info.width}x${info.height}`);
  const expected = reference(entry, style);
  let interior = 0;
  let wrong = 0;
  for (let y = 1; y < height - 1; y += 1) {
    for (let x = 1; x < width - 1; x += 1) {
      const value = uniform(expected, width, x, y);
      if (value === null) continue;
      interior += 1;
      const offset = (y * width + x) * 4;
      const wanted = value.split(",").map(Number);
      if (Math.abs(data[offset + 3] - wanted[3]) > 3 || (wanted[3] > 0 && [0, 1, 2].some((channel) => Math.abs(data[offset + channel] - wanted[channel]) > 3))) wrong += 1;
    }
  }
  return { interior, wrong };
}

let failed = 0;
for (const entry of fixture.cases.filter((entry) => entry.name.endsWith(suffix))) {
  const flat = await compare(entry, "flat", "flat");
  const shaded = await compare(entry, "shade", entry.request.drawing.fillStyle ?? "shaded");
  const line = lines(entry);
  failed += flat.wrong > flat.interior * 0.001 || shaded.wrong > shaded.interior * 0.001 || line.missing > line.expected * 0.005 || line.wrong > line.samples * 0.005 ? 1 : 0;
  console.log(`${entry.name}: flat ${flat.wrong}/${flat.interior} px wrong, ${entry.request.drawing.fillStyle ?? "shaded"} ${shaded.wrong}/${shaded.interior} px wrong, lines ${line.samples} drawn ${line.expected} candidate samples, ${line.missing} missing, ${line.wrong} wrong`);
  for (const example of line.examples) console.log("  ", example);
}
process.exit(failed ? 1 : 0);
