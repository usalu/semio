const base = "/🔌️plugin-modules/";
const component = "semio_hub_stdio_pdf_1_7_editor_prototype_component";
const paths = {
  bridge: base + "📘️stdio-pdf/🌉️bridge.js",
  javascript: base + "📘️stdio-pdf/" + component + ".js",
  core: base + "📘️stdio-pdf/" + component + ".core.wasm.gz.bin",
};
const roots = [base + "🗄️stdio/", base + "📘️stdio-pdf/"];

function decoded(path) {
  if (typeof path !== "string" || !path.startsWith("/")) return null;
  try {
    const segments = path.split("/").map(decodeURIComponent);
    return segments.some(segment => segment.includes("/") || segment.includes("\\") || segment === "." || segment === "..") ? null : segments.join("/");
  } catch { return null; }
}

/** 🛂️ Checks completed split-owner transfers from the current page and dedicated-worker observer. */
export function splitStartupWitness(capture) {
  if (!capture || !Array.isArray(capture.routes) || capture.dropped !== 0 ||
      !Array.isArray(capture.errors) || capture.errors.length !== 0 ||
      !Number.isInteger(capture.workerLanes) || capture.workerLanes < 1) return { pass: false, reason: "incomplete-observer" };
  const successful = new Set();
  for (const row of capture.routes) {
    const path = decoded(row?.path);
    if (path === null || typeof row.method !== "string" || !["page", "worker"].includes(row.target)) return { pass: false, reason: "invalid-route" };
    if (!roots.some(root => path.startsWith(root))) continue;
    if (row.done !== "complete" || !Number.isInteger(row.status) || row.status < 200 || row.status >= 300) return { pass: false, reason: "owner-route-failed" };
    if (row.method === "GET" && row.target === "worker") successful.add(path);
  }
  return Object.values(paths).every(path => successful.has(path))
    ? { pass: true, reason: "observed" }
    : { pass: false, reason: "missing-pdf-component" };
}
