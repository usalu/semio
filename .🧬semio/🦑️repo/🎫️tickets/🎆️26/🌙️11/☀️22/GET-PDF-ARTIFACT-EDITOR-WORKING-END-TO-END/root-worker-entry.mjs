export const ROOT_WORKER_PATH = "/semio-origin-worker.js";
/** 👷️ Render the one origin-root module entry from a build-owned service-worker artifact URL. */
export function rootWorkerEntry(origin, input, emitted) {
  const base = new URL(origin);
  if (base.origin !== origin || !["http:", "https:"].includes(base.protocol)) throw Error("invalid origin");
  if (typeof input !== "string" || /[\u0000-\u0020\u007f\\?#]/u.test(input)) throw Error("invalid worker URL");
  let raw = input;
  if (input.startsWith(origin + "/")) raw = input.slice(origin.length);
  else if (!input.startsWith("/") || input.startsWith("//")) throw Error("worker must be same-origin absolute path");
  const pieces = raw.slice(1).split("/");
  const decoded = pieces.map(piece => decodeURIComponent(piece));
  if (decoded.some(part => !part || part === "." || part === ".." || /[\/\\\u0000-\u001f\u007f]/u.test(part))) throw Error("invalid worker path");
  const path = "/" + decoded.map(encodeURIComponent).join("/");
  if (path === ROOT_WORKER_PATH || !path.endsWith(".js") || !emitted.has(path)) throw Error("worker not in build outputs");
  return `import ${JSON.stringify(path)};\n`;
}
