/** 📍️ Chooses an interior grid point whose plan position is unoccupied by sources or listeners. */
export function newPointPosition(scene) {
  const { width, depth, height } = scene.room;
  const occupied = [...scene.sources, ...scene.receivers];
  for (const row of [5, 1, 2, 3, 4, 6, 7, 8, 9]) {
    for (let column = 1; column <= 9; column++) {
      const point = { x: width * column / 10, y: depth * row / 10, z: height / 2 };
      if (occupied.every(({ position }) => position.x !== point.x || position.y !== point.y)) return point;
    }
  }
  return null;
}

import { validateScene } from "./engine.mjs";

const same = (left, right) => JSON.stringify(left) === JSON.stringify(right);

function exact(value, keys) {
  return value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}

function editPoint(points, change, member) {
  const operation = change.type;
  if (operation === "add" + member) {
    const field = member.toLowerCase();
    if (!exact(change, ["type", field])) return false;
    points.push(change[field]);
    return true;
  }
  const index = points.findIndex(({ id }) => id === change.id);
  if (index < 0) return false;
  if (operation === "remove" + member && exact(change, ["type", "id"])) {
    points.splice(index, 1);
    return true;
  }
  if (operation === "move" + member && exact(change, ["type", "id", "position"])) {
    points[index].position = change.position;
    return true;
  }
  if (operation === "setReceiverHeading" && exact(change, ["type", "id", "heading"])) {
    points[index].heading = change.heading;
    return true;
  }
  if (operation === "setSourceDirectivity" && exact(change, ["type", "id", "heading", "directivity"])) {
    points[index].heading = change.heading;
    points[index].directivity = change.directivity;
    return true;
  }
  if (operation === "setSourcePower" && exact(change, ["type", "id", "power"])) {
    points[index].power = change.power;
    return true;
  }
  return false;
}

function applyChange(scene, change) {
  switch (change?.type) {
    case "setDimensions":
      if (!exact(change, ["type", "width", "depth", "height"])) return false;
      for (const field of ["width", "depth", "height"]) scene.room[field] = change[field];
      return true;
    case "replaceScene":
      if (!exact(change, ["type", "scene"]) || validateScene(change.scene).length) return false;
      Object.assign(scene, change.scene);
      return true;
    case "setAirAbsorption":
      if (!exact(change, ["type", "relativeHumidity", "airAbsorption"])) return false;
      scene.room.relativeHumidity = change.relativeHumidity;
      scene.room.airAbsorption = change.airAbsorption;
      return true;
    case "setTemperature":
      if (!exact(change, ["type", "temperature"])) return false;
      scene.room.temperature = change.temperature;
      return true;
    case "setAbsorption":
      if (!exact(change, ["type", "boundary", "coefficients"]) || typeof change.boundary !== "string" || !Object.hasOwn(scene.room.boundaries, change.boundary)) return false;
      scene.room.boundaries[change.boundary] = change.coefficients;
      return true;
    case "addSource":
    case "removeSource":
    case "moveSource":
    case "setSourcePower":
    case "setSourceDirectivity":
      return editPoint(scene.sources, change, "Source");
    case "addReceiver":
    case "removeReceiver":
    case "moveReceiver":
    case "setReceiverHeading":
      return editPoint(scene.receivers, change, "Receiver");
    default:
      return false;
  }
}

/** 🪵️ Replays a compatible room event or declines a revision gap or invalid candidate scene. */
export function applyRoomEvent(state, event) {
  if (!Number.isSafeInteger(state.revision) || state.revision < 0 || !exact(event, ["revision", "change"]) || !Number.isSafeInteger(event.revision) || event.revision !== state.revision + 1 || validateScene(state.scene).length) return null;
  const scene = structuredClone(state.scene);
  const change = structuredClone(event.change);
  return applyChange(scene, change) && validateScene(scene).length === 0 ? { revision: event.revision, scene } : null;
}

/** 🗣️ Checks the expected revision and proposed room edit before producing an event. */
export function decideRoomEdit(state, command) {
  if (!exact(command, ["expectedRevision", "change"]) || command.expectedRevision !== state.revision) return null;
  const event = { revision: state.revision + 1, change: command.change };
  return applyRoomEvent(state, event) ? structuredClone(event) : null;
}

function collectPointChanges(changes, previous, next, member) {
  for (const point of previous) {
    const updated = next.find(({ id }) => id === point.id);
    if (!updated) {
      changes.push({ type: "remove" + member, id: point.id });
      continue;
    }
    if (!same(point.position, updated.position)) changes.push({ type: "move" + member, id: point.id, position: updated.position });
    if (member === "Source" && point.power !== updated.power) changes.push({ type: "setSourcePower", id: point.id, power: updated.power });
    if (member === "Source" && (point.heading !== updated.heading || point.directivity !== updated.directivity)) {
      changes.push({ type: "setSourceDirectivity", id: point.id, heading: updated.heading, directivity: updated.directivity });
    }
    if (member === "Receiver" && point.heading !== updated.heading) changes.push({ type: "setReceiverHeading", id: point.id, heading: updated.heading });
  }
  for (const point of next) {
    if (!previous.some(({ id }) => id === point.id)) changes.push({ type: "add" + member, [member.toLowerCase()]: point });
  }
}

/** 🧭️ Selects a typed change when one event reproduces the proposed scene exactly. */
export function changeBetweenScenes(previous, next) {
  if (validateScene(next).length) return null;
  const changes = [];
  const { width, depth, height, temperature, relativeHumidity, airAbsorption, boundaries } = next.room;
  if (previous.room.relativeHumidity !== relativeHumidity || previous.room.airAbsorption !== airAbsorption) {
    changes.push({ type: "setAirAbsorption", relativeHumidity, airAbsorption });
  }
  if (previous.room.temperature !== temperature) changes.push({ type: "setTemperature", temperature });
  if (["width", "depth", "height"].some((key) => previous.room[key] !== next.room[key])) changes.push({ type: "setDimensions", width, depth, height });
  for (const [boundary, coefficients] of Object.entries(boundaries)) {
    if (!same(previous.room.boundaries[boundary], coefficients)) changes.push({ type: "setAbsorption", boundary, coefficients });
  }
  collectPointChanges(changes, previous.sources, next.sources, "Source");
  collectPointChanges(changes, previous.receivers, next.receivers, "Receiver");
  if (changes.length !== 1) return null;
  const [change] = changes;
  const projected = applyRoomEvent({ revision: 0, scene: previous }, { revision: 1, change });
  return projected && same(projected.scene, next) ? change : null;
}
