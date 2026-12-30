import { propagationSpeed } from "./engine.mjs";

const MAX_MODES = 64;
const MAX_PRESSURE_GRID = 129;
const MAX_MODE_INDEX = 320;

const validDimension = (length) => Number.isFinite(length) && length >= 0.5 && length <= 100;
const validGrid = (size) => Number.isInteger(size) && size >= 2 && size <= MAX_PRESSURE_GRID;

const kinds = ["axial", "tangential", "oblique"];

function compareModes(first, second) {
  return first.frequencyHz - second.frequencyHz
    || first.indices[0] - second.indices[0]
    || first.indices[1] - second.indices[1]
    || first.indices[2] - second.indices[2];
}

/** 🎚️ Lists rigid-wall modes, visiting each index tuple through its first nonzero axis. */
export function roomModes(room, ceilingHz) {
  const dimensions = [room?.width, room?.depth, room?.height];
  if (!dimensions.every(validDimension)
    || !Number.isFinite(room?.temperature) || room.temperature < -20 || room.temperature > 50
    || !Number.isFinite(ceilingHz) || ceilingHz < 50 || ceilingHz > 500) {
    throw new RangeError("Invalid room dimensions, temperature or mode frequency ceiling");
  }

  const scale = propagationSpeed(room.temperature) / 2;
  const frontier = [{ indices: [0, 0, 0], frequencyHz: 0 }];
  const modes = [];
  while (frontier.length && modes.length < MAX_MODES) {
    let next = 0;
    for (let cursor = 1; cursor < frontier.length; cursor++) {
      if (compareModes(frontier[cursor], frontier[next]) < 0) next = cursor;
    }
    const [mode] = frontier.splice(next, 1);
    const [x, y] = mode.indices;
    if (mode.frequencyHz > 0) {
      const axes = mode.indices.filter((index) => index > 0).length;
      modes.push({ ...mode, kind: kinds[axes - 1] });
    }

    const children = x ? 1 : y ? 2 : 3;
    for (let axis = 0; axis < children; axis++) {
      const indices = [...mode.indices];
      indices[axis]++;
      const [a, b, c] = indices.map((index, i) => index / dimensions[i]);
      const frequencyHz = scale * Math.sqrt(a * a + b * b + c * c);
      if (frequencyHz <= ceilingHz) frontier.push({ indices, frequencyHz });
    }
  }
  return { ceilingHz, modes, truncated: frontier.length > 0 };
}

/** 📊️ Samples a rigid-wall mode normalized to its full-room antinode pressure. */
export function modePressureSlice(room, indices, height, columns = 21, rows = 21) {
  const orders = Array.isArray(indices) ? [...indices] : [];
  if (![room?.width, room?.depth, room?.height].every(validDimension)
    || orders.length !== 3 || !orders.some(Boolean)
    || !orders.every((index) => Number.isInteger(index) && index >= 0 && index <= MAX_MODE_INDEX)
    || !Number.isFinite(height) || height < 0 || height > room.height
    || !validGrid(columns) || !validGrid(rows)) {
    throw new RangeError("Invalid mode pressure geometry or sample grid");
  }

  const [nx, ny, nz] = orders;
  const vertical = Math.cos(nz * Math.PI * height / room.height);
  const x = Array.from({ length: columns }, (_, column) => Math.cos(nx * Math.PI * column / (columns - 1)));
  const y = Array.from({ length: rows }, (_, row) => vertical * Math.cos(ny * Math.PI * row / (rows - 1)));
  const values = new Array(columns * rows);
  for (let row = 0; row < rows; row++) {
    for (let column = 0; column < columns; column++) {
      values[row * columns + column] = x[column] * y[row];
    }
  }
  return { indices: orders, height, columns, rows, values };
}
