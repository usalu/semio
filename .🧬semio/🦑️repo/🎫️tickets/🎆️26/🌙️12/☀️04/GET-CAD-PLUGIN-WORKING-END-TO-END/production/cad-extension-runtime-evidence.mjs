/** 📬️ Actual successful module responses attributable to one extension in the selected release. */
export function cadExtensionActivationRoutes(responses, origin, release, extension) {
  const prefix = "/r/" + release + "/🧩️extension-modules/" + extension.directory + "/";
  const files = new Set([prefix + "🔣️.json", prefix + "🌉️bridge.js"]);
  if (extension.file) files.add(prefix + extension.file);
  const matched = new Set();
  for (const response of responses) {
    if (response.method !== "GET" || response.status < 200 || response.status >= 300) continue;
    if (!URL.canParse(response.url)) continue;
    const url = new URL(response.url);
    if (url.origin !== origin) continue;
    let path;
    try { path = decodeURIComponent(url.pathname); }
    catch { continue; }
    if (files.has(path)) matched.add(path);
  }
  return [...matched];
}
