import { airAttenuationBands, airborneEnergy } from "./atmosphere.mjs";
import { OCTAVE_BANDS, REFERENCE_RADIUS, propagationSpeed, sourceRadiation, validateScene } from "./engine.mjs";

export const MIN_SPECULAR_ORDER = 2;
export const MAX_SPECULAR_ORDER = 40;
export const MAX_PATHS_PER_TURN = 4096;
const EDGE_DISTANCE = 1e-9;
const axes = [
  ["x", "width", "left", "right"],
  ["y", "depth", "front", "back"],
  ["z", "height", "floor", "ceiling"],
];

function pair(scene, sourceId, receiverId) {
  return [scene.sources.find(({ id }) => id === sourceId), scene.receivers.find(({ id }) => id === receiverId)];
}

export function specularPairAvailable(scene, sourceId, receiverId) {
  return pair(scene, sourceId, receiverId).every((point) => point && axes.every(([axis, dimension]) => {
    const position = point.position[axis];
    return position > EDGE_DISTANCE && position < scene.room[dimension] - EDGE_DISTANCE;
  }));
}

export function specularPathCount(order) {
  return 1 + (2 * order * (order + 1) * (2 * order + 1)) / 3 + 2 * order;
}

function axisImages(room, source, receiver, order, [axis, dimension, lowWall, highWall]) {
  const size = room[dimension];
  const low = room.boundaries[lowWall];
  const high = room.boundaries[highWall];
  return Array.from({ length: 2 * order + 1 }, (_, index) => {
    const tile = index - order;
    const steps = Math.abs(tile);
    const pairs = Math.floor(steps / 2);
    const odd = steps % 2;
    const image = tile * size + (odd ? size - source.position[axis] : source.position[axis]);
    const lowHits = pairs + (tile < 0 ? odd : 0);
    const highHits = pairs + (tile > 0 ? odd : 0);
    const delta = receiver.position[axis] - image;
    return {
      squared: delta ** 2,
      departure: odd ? -delta : delta,
      reflection: low.map((absorption, band) => (1 - absorption) ** lowHits * (1 - high[band]) ** highHits),
    };
  });
}

function accumulator() {
  return { early50: 0, late50: 0, early80: 0, late80: 0, direct: 0, reflected: 0, moment: 0 };
}

function metrics({ early50, late50, early80, late80, direct, reflected, moment }) {
  const total = direct + reflected;
  const ratio = (a, b) => a > 0 && b > 0 ? 10 * (Math.log10(a) - Math.log10(b)) : null;
  return {
    clarity50: ratio(early50, late50),
    clarity80: ratio(early80, late80),
    definition50: total > 0 ? Math.min(1, early50 / total) : null,
    directToReverberant: ratio(direct, reflected),
    centreTime: total > 0 ? moment / total : null,
  };
}

export function createSpecularAnalysis({ scene, sourceId, receiverId, maxOrder }) {
  const errors = validateScene(scene);
  if (errors.length) throw new RangeError(errors.join("; "));
  if (!Number.isInteger(maxOrder) || maxOrder < MIN_SPECULAR_ORDER || maxOrder > MAX_SPECULAR_ORDER) throw new RangeError("Invalid reflection order.");
  if (!specularPairAvailable(scene, sourceId, receiverId)) throw new RangeError("Both endpoints must be in the room interior.");
  const [source, receiver] = pair(scene, sourceId, receiverId);
  const [xs, ys, zs] = axes.map((axis) => axisImages(scene.room, source, receiver, maxOrder, axis));
  const directDistance = Math.sqrt(xs[maxOrder].squared + ys[maxOrder].squared + zs[maxOrder].squared);
  const speed = propagationSpeed(scene.room.temperature);
  const radiated = sourceRadiation(source);
  const air = scene.room.airAbsorption ? airAttenuationBands(scene.room.temperature, scene.room.relativeHumidity, OCTAVE_BANDS) : null;
  const total = specularPathCount(maxOrder);
  const sums = OCTAVE_BANDS.map(accumulator);
  let completed = 0, x = -maxOrder, y = 0, z = 0;
  let result;

  function accumulate() {
    const xImage = xs[x + maxOrder], yImage = ys[y + maxOrder], zImage = zs[z + maxOrder];
    const distance = Math.sqrt(xImage.squared + yImage.squared + zImage.squared);
    const elapsed = Math.max(0, (distance - directDistance) / speed);
    const early50 = elapsed <= 0.05 ? "early50" : "late50";
    const early80 = elapsed <= 0.08 ? "early80" : "late80";
    const pathKind = x === 0 && y === 0 && z === 0 ? "direct" : "reflected";
    const power = radiated(xImage.departure, yImage.departure, zImage.departure, distance || undefined);
    const spreading = power / (4 * Math.PI * Math.max(REFERENCE_RADIUS, distance) ** 2);
    for (let band = 0; band < sums.length; band += 1) {
      const energy = spreading * xImage.reflection[band] * yImage.reflection[band] * zImage.reflection[band] * (air ? airborneEnergy(air[band], distance) : 1);
      const sum = sums[band];
      sum[pathKind] += energy;
      sum[early50] += energy;
      sum[early80] += energy;
      sum.moment += energy * elapsed;
    }
  }

  function advance() {
    const yLimit = maxOrder - Math.abs(x);
    const zLimit = yLimit - Math.abs(y);
    if (z < zLimit) {
      z += 1;
    } else if (y < yLimit) {
      y += 1;
      z = Math.abs(y) - yLimit;
    } else if (x < maxOrder) {
      x += 1;
      y = Math.abs(x) - maxOrder;
      z = 0;
    }
  }

  function step(budget = MAX_PATHS_PER_TURN) {
    if (!Number.isInteger(budget) || budget < 1 || budget > MAX_PATHS_PER_TURN) throw new RangeError("Invalid path budget.");
    const end = Math.min(total, completed + budget);
    while (completed < end) {
      accumulate();
      advance();
      completed += 1;
    }
    if (completed === total && !result) {
      const broadband = accumulator();
      for (const sum of sums) for (const key of Object.keys(broadband)) broadband[key] += sum[key];
      result = {
        model: "specular", sourceId, receiverId, maxOrder, pathCount: total,
        broadband: metrics(broadband),
        bands: sums.map((sum, index) => ({ frequency: OCTAVE_BANDS[index], ...metrics(sum) })),
      };
    }
    return { completed, total, result };
  }

  return { step };
}
