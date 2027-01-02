import { airAttenuationBands, airborneEnergy } from "./atmosphere.mjs";

export const OCTAVE_BANDS = Object.freeze([125, 250, 500, 1000, 2000, 4000]);
const BOUNDARIES = ["left", "right", "front", "back", "floor", "ceiling"];
const AXES = ["x", "y", "z"];
const REFERENCE_SPEED = 343;
export const MAX_POINTS = 8;
export const ROOM_DIMENSIONS = Object.freeze({ min: 0.5, max: 100 });
export const REFERENCE_RADIUS = 0.1;
export const propagationSpeed = (temperature) => REFERENCE_SPEED * Math.sqrt((temperature + 273.15) / 293.15);

export function createDefaultScene() {
  return {
    room: { width: 10, depth: 8, height: 3, temperature: 20, relativeHumidity: 50, airAbsorption: false, boundaries: Object.fromEntries(BOUNDARIES.map((name) => [name, [0.2, 0.2, 0.2, 0.2, 0.2, 0.2]])) },
    sources: [{ id: "source-1", position: { x: 2, y: 4, z: 1.5 }, power: 1, heading: 0, directivity: "omni" }],
    receivers: [{ id: "receiver-1", position: { x: 6, y: 4, z: 1.5 }, heading: 0 }],
  };
}

export function validateScene(scene) {
  const errors = [];
  const object = (value, keys, label) => {
    if (!value || typeof value !== "object" || Array.isArray(value)) {
      errors.push(label + " must be an object");
      return false;
    }
    for (const key of keys) if (!Object.hasOwn(value, key)) errors.push(label + "." + key + " is required");
    for (const key of Object.keys(value)) if (!keys.includes(key)) errors.push(label + "." + key + " is not allowed");
    return true;
  };
  const number = (value, label, min, inclusive = true, max = Infinity) => {
    if (typeof value !== "number" || !Number.isFinite(value) || (inclusive ? value < min : value <= min) || value > max) errors.push(label + " is out of range");
  };
  if (!object(scene, ["room", "sources", "receivers"], "scene")) return errors;
  const room = scene.room;
  if (object(room, ["width", "depth", "height", "temperature", "relativeHumidity", "airAbsorption", "boundaries"], "room")) {
    for (const key of ["width", "depth", "height"]) number(room[key], "room." + key, ROOM_DIMENSIONS.min, true, ROOM_DIMENSIONS.max);
    number(room.temperature, "room.temperature", -20, true, 50);
    number(room.relativeHumidity, "room.relativeHumidity", 10, true, 100);
    if (typeof room.airAbsorption !== "boolean") errors.push("room.airAbsorption must be a boolean");
    if (object(room.boundaries, BOUNDARIES, "room.boundaries"))
      for (const name of BOUNDARIES) {
        const values = room.boundaries[name];
        if (!Array.isArray(values) || values.length !== 6) errors.push(name + " must contain six coefficients");
        else values.forEach((value, i) => number(value, name + "[" + i + "]", 0, true, 1));
      }
  }
  for (const [kind, fields] of [
    ["sources", ["id", "position", "power", "heading", "directivity"]],
    ["receivers", ["id", "position", "heading"]],
  ]) {
    const items = scene[kind];
    if (!Array.isArray(items) || !items.length || items.length > MAX_POINTS) {
      errors.push(kind + " must contain between one and eight entries");
      continue;
    }
    const ids = new Set();
    for (const [i, item] of items.entries()) {
      const label = kind + "[" + i + "]";
      if (!object(item, fields, label)) continue;
      if (typeof item.id !== "string" || !item.id.length || /[\uD800-\uDFFF]/u.test(item.id) || [...item.id].length > 128 || ids.has(item.id)) errors.push(label + ".id must be unique and contain 1–128 Unicode scalar values");
      ids.add(item.id);
      number(item.heading, label + ".heading", -180, true, 180);
      if (kind === "sources") {
        number(item.power, label + ".power", 0.01, true, 100);
        if (item.directivity !== "omni" && item.directivity !== "cardioid") errors.push(label + ".directivity is invalid");
      }
      if (object(item.position, AXES, label + ".position"))
        for (const [axis, dimension] of [
          ["x", "width"],
          ["y", "depth"],
          ["z", "height"],
        ])
          number(item.position[axis], label + ".position." + axis, 0, true, room?.[dimension]);
    }
  }
  if (!errors.length)
    for (const source of scene.sources)
      for (const receiver of scene.receivers) {
        if (AXES.every((axis) => source.position[axis] === receiver.position[axis])) errors.push("source and receiver must occupy different positions");
      }
  return errors;
}

/** 📡 Computes radiated power along a departure vector with total power conserved. */
export function sourceRadiation({ power, heading, directivity }) {
  if (directivity === "omni") return () => power;
  const angle = heading * Math.PI / 180;
  const east = Math.sin(angle), north = Math.cos(angle);
  const mean = 0.505 ** 2 + 0.495 ** 2 / 3;
  return (dx, dy, dz, distance = Math.hypot(dx, dy, dz)) => {
    const cosine = Math.max(-1, Math.min(1, east * (dx / distance) + north * (dy / distance)));
    return power * (0.505 + 0.495 * cosine) ** 2 / mean;
  };
}

function path(receiver, image, coefficients, speed, power, air) {
  const delta = Object.fromEntries(AXES.map((axis) => [axis, image[axis] - receiver.position[axis]]));
  const squared = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
  const scale = Math.max(Math.abs(delta.x), Math.abs(delta.y), Math.abs(delta.z));
  const distance = squared >= 2.2250738585072014e-308 ? Math.sqrt(squared) : scale ? scale * Math.sqrt((delta.x / scale) ** 2 + (delta.y / scale) ** 2 + (delta.z / scale) ** 2) : 0;
  if (!distance) return null;
  const spreading = power / (4 * Math.PI * Math.max(REFERENCE_RADIUS, distance) ** 2);
  const bands = coefficients.map((value, index) => spreading * value * (air ? airborneEnergy(air[index], distance) : 1));
  return { order: 0, points: [], boundaries: [], distance, delay: distance / speed, direction: Object.fromEntries(AXES.map((axis) => [axis, delta[axis] / distance])), energy: bands.reduce((a, b) => a + b, 0) / bands.length, bands };
}


function decayContext(pair, bandIndex) {
  if (bandIndex !== null && (!Number.isInteger(bandIndex) || bandIndex < 0 || bandIndex >= 6)) throw new RangeError("bandIndex must be null or an octave index");
  const indices = bandIndex === null ? [0, 1, 2, 3, 4, 5] : [bandIndex];
  if (indices.some((i) => pair.late[i].rt60 === null)) return null;
  const paths = [pair.direct, ...pair.reflections];
  const reference = pair.direct.delay;
  const energyAt = (time) => {
    const absolute = reference + time;
    let energy = 0;
    for (const p of paths) if (p.delay >= absolute) for (const i of indices) energy += p.bands[i];
    for (const i of indices) {
      const t = pair.late[i];
      energy += t.energy * Math.exp(-Math.log(1e6) * Math.max(0, absolute - t.start) / t.rt60);
    }
    return energy / indices.length;
  };
  const total = energyAt(0);
  const end = Math.max(0, ...paths.map((p) => p.delay - reference), ...indices.map((i) => pair.late[i].start - reference + pair.late[i].rt60 * 2));
  return { energyAt, total, end };
}

export function sampleDecay(pair, bandIndex, times) {
  const context = decayContext(pair, bandIndex);
  return times.map((time) => {
    if (!Number.isFinite(time) || time < 0) throw new RangeError("times must be finite and non-negative");
    if (!context || context.total <= 0) return null;
    const energy = context.energyAt(time);
    return energy > 0 ? 10 * Math.log10(energy / context.total) : null;
  });
}

export function estimateDecay(pair, bandIndex) {
  const context = decayContext(pair, bandIndex);
  const empty = { edt: null, t20: null, t30: null };
  if (!context || context.total <= 0 || context.end <= 0) return empty;
  const crossing = (db) => {
    if (db === 0) return 0;
    const target = context.total * 10 ** (db / 10);
    if (context.energyAt(context.end) > target) return null;
    let low = 0, high = context.end;
    for (let i = 0; i < 60; i++) {
      const mid = (low + high) / 2;
      if (context.energyAt(mid) > target) low = mid;
      else high = mid;
    }
    const energy = context.energyAt(high);
    return Math.abs(energy - target) <= target * 1e-6 ? high : null;
  };
  const c10 = crossing(-10), c5 = crossing(-5), c25 = crossing(-25), c35 = crossing(-35);
  const duration = (a, b, span) => a !== null && b !== null && b > a ? (b - a) * 60 / span : null;
  return { edt: duration(0, c10, 10), t20: duration(c5, c25, 20), t30: duration(c5, c35, 30) };
}

function simulateScene(scene, includeDecay) {
  const errors = validateScene(scene);
  if (errors.length) throw new RangeError(errors.join("; "));
  const { room, sources, receivers } = scene;
  const { width, depth, height, boundaries } = room;
  const speedOfSound = propagationSpeed(room.temperature);
  const volume = width * depth * height;
  const areas = { left: depth * height, right: depth * height, front: width * height, back: width * height, floor: width * depth, ceiling: width * depth };
  const surfaceArea = Object.values(areas).reduce((a, b) => a + b, 0);
  const air = room.airAbsorption ? airAttenuationBands(room.temperature, room.relativeHumidity, OCTAVE_BANDS) : null;
  const decayFactor = 0.161 * volume * REFERENCE_SPEED / speedOfSound;
  const airAreas = OCTAVE_BANDS.map((_, index) => decayFactor * (air?.[index] ?? 0) * speedOfSound / 60);
  const bands = OCTAVE_BANDS.map((frequency, index) => {
    const absorptionArea = BOUNDARIES.reduce((sum, name) => sum + areas[name] * boundaries[name][index], 0);
    const airArea = airAreas[index];
    const hasAbsorption = absorptionArea > Number.EPSILON * surfaceArea || airArea > 0;
    const eyringArea = -surfaceArea * Math.log1p(-Math.min(1, absorptionArea / surfaceArea));
    return {
      frequency,
      absorptionArea,
      airAttenuationDbPerMeter: air?.[index] ?? 0,
      rt60: hasAbsorption ? decayFactor / (absorptionArea + airArea) : null,
      eyringRt60: hasAbsorption ? decayFactor / (eyringArea + airArea) : null,
    };
  });
  const planes = [
    ["left", "x", 0],
    ["right", "x", width],
    ["front", "y", 0],
    ["back", "y", depth],
    ["floor", "z", 0],
    ["ceiling", "z", height],
  ];
  const pairs = sources.flatMap((source) =>
    receivers.map((receiver) => {
      const radiated = sourceRadiation(source);
      const powerToward = ({ x, y, z }) => radiated(x - source.position.x, y - source.position.y, z - source.position.z);
      const direct = path(receiver, source.position, OCTAVE_BANDS.map(() => 1), speedOfSound, powerToward(receiver.position), air);
      const dimensions = { x: width, y: depth, z: height };
      const intersection = (from, target, axis, plane) => {
        const denominator = target[axis] - from[axis];
        if (!denominator) return null;
        const t = (plane - from[axis]) / denominator;
        if (t <= 1e-10 || t >= 1 - 1e-10) return null;
        const point = Object.fromEntries(AXES.map((key) => [key, key === axis ? plane : from[key] + t * (target[key] - from[key])]));
        if (AXES.some((key) => key !== axis && (point[key] <= 1e-9 || point[key] >= dimensions[key] - 1e-9))) return null;
        return point;
      };
      const reflections = planes.flatMap(([name, axis, plane]) => {
        const image = { ...source.position, [axis]: 2 * plane - source.position[axis] };
        const point = intersection(receiver.position, image, axis, plane);
        if (!point) return [];
        const reflected = path(receiver, image, boundaries[name].map((value) => 1 - value), speedOfSound, powerToward(point), air);
        return reflected ? [{ ...reflected, order: 1, points: [point], boundaries: [name] }] : [];
      });
      for (const [firstName, firstAxis, firstPlane] of planes) for (const [lastName, lastAxis, lastPlane] of planes) {
        if (firstName === lastName) continue;
        const firstImage = { ...source.position, [firstAxis]: 2 * firstPlane - source.position[firstAxis] };
        const image = { ...firstImage, [lastAxis]: 2 * lastPlane - firstImage[lastAxis] };
        const last = intersection(receiver.position, image, lastAxis, lastPlane);
        if (!last) continue;
        const first = intersection(last, firstImage, firstAxis, firstPlane);
        if (!first) continue;
        const coefficients = boundaries[firstName].map((value, i) => (1 - value) * (1 - boundaries[lastName][i]));
        const reflected = path(receiver, image, coefficients, speedOfSound, powerToward(first), air);
        if (reflected) reflections.push({ ...reflected, order: 2, points: [first, last], boundaries: [firstName, lastName] });
      }
      reflections.sort((a, b) => a.delay - b.delay || (a.boundaries.join("/") < b.boundaries.join("/") ? -1 : a.boundaries.join("/") > b.boundaries.join("/") ? 1 : 0));
      const late = bands.map((band, index) => ({
        start: direct.delay + 0.08,
        rt60: band.rt60,
        energy: band.rt60 !== null ? (source.power * Math.max(0, 1 - band.absorptionArea / surfaceArea)) / (Math.PI * (band.absorptionArea + airAreas[index])) : 0,
      }));
      const metrics = (indices) => {
        if (indices.some((i) => late[i].rt60 === null)) return { clarity50: null, clarity80: null, definition50: null, directToReverberant: null, centreTime: null };
        const paths = [direct, ...reflections];
        const mean = (values) => indices.reduce((sum, i) => sum + values[i], 0) / indices.length;
        const directEnergy = mean(direct.bands);
        let reflectedEnergy = 0;
        let pathMoment = 0;
        for (const reflection of reflections) {
          const energy = mean(reflection.bands);
          reflectedEnergy += energy;
          pathMoment += (reflection.delay - direct.delay) * energy;
        }
        let tailEnergy = 0;
        let tailMoment = 0;
        for (const index of indices) {
          const tail = late[index];
          tailEnergy += tail.energy;
          tailMoment += tail.energy * (tail.start - direct.delay + tail.rt60 / Math.log(1e6));
        }
        const reverberant = reflectedEnergy + tailEnergy / indices.length;
        const total = directEnergy + reverberant;
        const earlyAt = (cutoff) => {
          const threshold = direct.delay + cutoff;
          return (
            paths.filter((item) => item.delay <= threshold).reduce((sum, item) => sum + mean(item.bands), 0) +
            indices.reduce((sum, i) => {
              const tail = late[i];
              return sum + (threshold > tail.start ? tail.energy * (1 - Math.exp((-Math.log(1e6) * (threshold - tail.start)) / tail.rt60)) : 0);
            }, 0) /
              indices.length
          );
        };
        const early50 = earlyAt(0.05);
        const early80 = earlyAt(0.08);
        const ratio = (a, b) => (a > 0 && b > 1e-15 ? 10 * Math.log10(a / b) : null);
        return { clarity50: ratio(early50, total - early50), clarity80: ratio(early80, total - early80), definition50: total > 0 ? Math.min(1, early50 / total) : null, directToReverberant: ratio(directEnergy, reverberant), centreTime: total > 0 ? Math.max(0, (pathMoment + tailMoment / indices.length) / total) : null };
      };
      const pair = { sourceId: source.id, receiverId: receiver.id, receiverHeading: receiver.heading, distance: direct.distance, direct, reflections, late };
      const metricsByBand = includeDecay ? OCTAVE_BANDS.map((frequency, index) => ({ frequency, ...metrics([index]), ...estimateDecay(pair, index) })) : [];
      return { ...pair, ...metrics(OCTAVE_BANDS.map((_, i) => i)), ...(includeDecay ? estimateDecay(pair, null) : {}), metricsByBand };
    }),
  );
  return { volume, surfaceArea, speedOfSound, schroederFrequencyHz: schroederFrequencyHz(volume, bands[2].rt60, bands[3].rt60), bands, pairs };
}

export function schroederFrequencyHz(volume, rt60At500Hz, rt60At1000Hz) {
  if (![volume, rt60At500Hz, rt60At1000Hz].every(value => Number.isFinite(value) && value > 0)) return null;
  const frequency = 2000 * Math.sqrt((rt60At500Hz / 2 + rt60At1000Hz / 2) / volume);
  return Number.isFinite(frequency) && frequency > 0 ? frequency : null;
}

export function simulate(scene) {
  return simulateScene(scene, true);
}

export function coverageRow(scene, sourceId, grid, row) {
  const errors = validateScene(scene);
  if (errors.length) throw new RangeError(errors.join("; "));
  const source = scene.sources.find((item) => item.id === sourceId);
  if (!source) throw new RangeError("source not found");
  if (!grid || !Number.isInteger(grid.columns) || grid.columns < 1 || grid.columns > 32 || !Number.isInteger(grid.rows) || grid.rows < 1 || grid.rows > 32 || !Number.isFinite(grid.height) || grid.height < 0 || grid.height > scene.room.height || !Number.isInteger(row) || row < 0 || row >= grid.rows) throw new RangeError("invalid coverage grid");
  const y = scene.room.depth * (row + 0.5) / grid.rows;
  return Array.from({length: grid.columns}, (_, column) => {
    const x = scene.room.width * (column + 0.5) / grid.columns;
    const position = {x, y, z: grid.height};
    if (AXES.every((axis) => source.position[axis] === position[axis])) return {x, y, relativeDirectLevel: null, directToReverberant: null, clarity50: null};
    const input = {room: scene.room, sources: [source], receivers: [{id: "coverage", position, heading: 0}]};
    const pair = simulateScene(input, false).pairs[0];
    const relativeDirectLevel = 10 * Math.log10(4 * Math.PI * pair.direct.energy);
    return {x, y, relativeDirectLevel, directToReverberant: pair.directToReverberant, clarity50: pair.clarity50};
  });
}
