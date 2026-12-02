/** 📐️ Removes the obsolete budget fields from the captured requester wire without reserializing its UInt64. */
export function correctCapturedTessellation(extensionId, capability, request) {
  if (extensionId !== "flow-extension-brep" || capability !== "tessellate") return request;
  const corrected = request.replace(/,"budget":\d+,"wallMicros":\d+,/u, ",");
  if (corrected === request) return request;
  const keys = Object.keys(JSON.parse(corrected)).sort().join(",");
  return keys === "handle,nodeHash,tolerance,windowId,windowKindId" ? corrected : request;
}
