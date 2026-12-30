const LIMIT = 18_446_744_073_709_551_615n;
const uint = (value, nonzero = false) => typeof value === "string" && /^(0|[1-9][0-9]{0,19})$/.test(value) && BigInt(value) <= LIMIT && (!nonzero || value !== "0");
const number = value => typeof value === "number" && Number.isFinite(value);
const rect = value => Array.isArray(value) && value.length === 4 && value.every(number) && value[0] < value[2] && value[1] < value[3];
const sameArray = (a, b) => Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((value, i) => value === b[i]);
const uint32 = value => Number.isInteger(value) && value >= 0 && value <= 0xffff_ffff;
const keys = (value, expected) => value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).sort().join(",") === expected.slice().sort().join(",");

export function validOcrCustody(value) {
  if (!keys(value, ["version","document","appInstance","operation","generation","revision","page","geometry"])) return false;
  const g = value.geometry;
  if (!keys(g, ["mediaBox","cropBox","rotation","userUnit","rasterWidth","rasterHeight","pixelToPage"])) return false;
  if (value.version !== 1 || typeof value.document !== "string" || !value.document || !uint32(value.appInstance) || !uint(value.operation, true) || !uint(value.generation) || !uint32(value.page)) return false;
  if (!Array.isArray(value.revision) || value.revision.length !== 32 || !value.revision.every(n => Number.isInteger(n) && n >= 0 && n <= 255)) return false;
  if (!rect(g.mediaBox) || !rect(g.cropBox) || ![0,90,180,270].includes(g.rotation) || !number(g.userUnit) || g.userUnit <= 0) return false;
  if (!uint32(g.rasterWidth) || !uint32(g.rasterHeight) || !g.rasterWidth || !g.rasterHeight || g.rasterWidth * g.rasterHeight > 40_000_000) return false;
  const m = g.pixelToPage;
  if (!Array.isArray(m) || m.length !== 6 || !m.every(number)) return false;
  const det = m[0] * m[3] - m[1] * m[2];
  return Number.isFinite(det) && det !== 0;
}
export function admitOcrCustody(claim, source) {
  if (!validOcrCustody(claim) || !validOcrCustody(source)) return false;
  const a = claim.geometry, b = source.geometry;
  return claim.document === source.document && claim.appInstance === source.appInstance &&
    claim.operation === source.operation && claim.generation === source.generation &&
    claim.page === source.page && sameArray(claim.revision, source.revision) &&
    sameArray(a.mediaBox,b.mediaBox) && sameArray(a.cropBox,b.cropBox) &&
    a.rotation === b.rotation && a.userUnit === b.userUnit && a.rasterWidth === b.rasterWidth &&
    a.rasterHeight === b.rasterHeight && sameArray(a.pixelToPage,b.pixelToPage);
}
