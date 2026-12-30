/** 🔒️ Ticket-only admission model. Physical path custody and atomic commit are inputs, not implemented here. */
export function flatAdmission(row) {
 const path=row.path,parts=path.split("/");
 return path.length<=256 && parts[0]==="🧰️framework" && parts.length>1 && !/[\\:\u0000-\u001f\u007f]/u.test(path) && parts.every(p=>p!==""&&p!=="."&&p!=="..") && row.descriptorStable && row.payloadValid && row.parentSafe && row.uniqueIdentity && row.postValid && row.base===row.live;
}
export function distinctPaths(rows) { return new Set(rows.map(row=>row.path)).size===rows.length; }
