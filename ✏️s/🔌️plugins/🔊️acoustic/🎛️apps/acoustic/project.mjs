import { createDefaultScene, validateScene } from "./engine.mjs";

const format = "semio-acoustic";
const version = 1;
const view = Object.freeze({ source: 0, receiver: 0, surface: "left", signal: "pulse", mode: "room", volume: 0.35, showPaths: true });
const viewKeys = Object.keys(view);
const projectKeys = ["scene", ...viewKeys];

export function createProject(scene = createDefaultScene()) {
  return { scene, ...view };
}

export function validProject(project) {
  if (!project || Object.hasOwn(project, "heading") || validateScene(project.scene).length) return false;
  const { scene, source, receiver, surface, signal, mode, volume, showPaths } = project;
  return (
    Number.isInteger(source) &&
    source >= 0 &&
    source < scene.sources.length &&
    Number.isInteger(receiver) &&
    receiver >= 0 &&
    receiver < scene.receivers.length &&
    typeof surface === "string" &&
    Object.hasOwn(scene.room.boundaries, surface) &&
    ["pulse", "noise", "speech"].includes(signal) &&
    ["room", "direct", "dry"].includes(mode) &&
    Number.isFinite(volume) &&
    volume >= 0 &&
    volume <= 1 &&
    typeof showPaths === "boolean"
  );
}

function exactKeys(value, keys) {
  return value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}

export function decodeProject(data) {
  if (data?.format === format) {
    if (exactKeys(data, ["format", "version", "project"]) && data.version === version && exactKeys(data.project, projectKeys) && validProject(data.project)) return data.project;
  } else if (validateScene(data).length === 0) {
    return createProject(data);
  }
  throw new TypeError("Invalid Acoustic project.");
}

export function encodeProject(state) {
  if (!validProject(state)) throw new TypeError("Invalid Acoustic project.");
  return { format, version, project: Object.fromEntries(projectKeys.map((key) => [key, state[key]])) };
}
