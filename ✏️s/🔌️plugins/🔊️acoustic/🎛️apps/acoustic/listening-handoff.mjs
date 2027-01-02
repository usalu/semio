import { decodeProject, encodeProject, parseProjectFile } from "./project.mjs";

const exact = (value, keys) => value && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
const validAudio = (audio) => exact(audio, ["name", "size"]) && typeof audio.name === "string" && [...audio.name].length > 0 && [...audio.name].length <= 255 && !/[\/\\\uD800-\uDFFF]/u.test(audio.name) && Number.isSafeInteger(audio.size) && audio.size > 0 && audio.size <= 25 * 1024 * 1024;

/** 🎧 Creates a portable project reference without including local audio bytes. */
export function encodeListeningHandoff(project, audio) {
  if (!validAudio(audio)) throw new TypeError("Invalid listening audio reference.");
  return { format: "semio-acoustic-listening", version: 1, project: encodeProject(project), audio: { name: audio.name, size: audio.size } };
}

/** 📂 Reads a project or a handoff while preserving the original project contract. */
export function decodeListeningFile(bytes) {
  const data = parseProjectFile(bytes);
  if (data?.format !== "semio-acoustic-listening") return { project: decodeProject(data), audio: null };
  if (!exact(data, ["format", "version", "project", "audio"]) || data.version !== 1 || !validAudio(data.audio)) throw new TypeError("Invalid listening handoff.");
  return { project: decodeProject(data.project), audio: data.audio };
}

/** 🪪 Checks the user-selected file against the handoff's non-secret file details. */
export function matchesListeningFile(expected, file) {
  return validAudio(expected) && file?.name === expected.name && file?.size === expected.size;
}
