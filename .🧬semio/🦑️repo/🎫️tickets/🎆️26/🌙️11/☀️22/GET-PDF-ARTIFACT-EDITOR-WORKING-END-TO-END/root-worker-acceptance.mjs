const origin = "https://pdf.example";
const worker = origin + "/semio-origin-worker.js";
const assets = new Set(["/index.html", "/assets/a.js"]);

export function registration({ base, existing, owned, competing }) {
  if (base !== "/") return "unsupported";
  if (competing.some(url => url !== worker)) return "refuse";
  if (existing === "none") return competing.length === 0 ? "register" : "refuse";
  return owned && existing === worker ? "register" : "refuse";
}

export function route({ method, url }) {
  const request = new URL(url);
  if (request.origin !== origin || method !== "GET") return "network";
  if (request.pathname.startsWith("/_semio/plugin-modules/")) return "broker";
  if (request.search || request.hash) return "network";
  const path = request.pathname === "/" ? "/index.html" : request.pathname;
  return assets.has(path) ? "static" : "network";
}
