/** 📦️ Same-origin response and browser timing evidence for the preview proof. */
function pathFor(origin, value) {
 try { const url = new URL(value); return url.origin === origin ? decodeURIComponent(url.pathname) : null; } catch { return null; }
}
export function responseEvidence(origin, { url, status, kind, length }) {
 const path = pathFor(origin, url); if (path === null) return null;
 const parsed = length === null || length === undefined ? NaN : Number(length);
 return { path, status, kind, declaredLength: Number.isSafeInteger(parsed) && parsed >= 0 ? parsed : null };
}
export function declaredTotal(rows) { return rows.reduce((sum, row) => sum + (row.status >= 200 && row.status < 300 ? row.declaredLength ?? 0 : 0), 0); }
export function resourceTimingEvidence(origin, entry) {
 const path = pathFor(origin, entry.name); if (path === null) return null;
 const { initiatorType, startTime, responseEnd, transferSize, encodedBodySize, decodedBodySize } = entry;
 return { path, initiatorType, startTime, responseEnd, transferSize, encodedBodySize, decodedBodySize };
}
