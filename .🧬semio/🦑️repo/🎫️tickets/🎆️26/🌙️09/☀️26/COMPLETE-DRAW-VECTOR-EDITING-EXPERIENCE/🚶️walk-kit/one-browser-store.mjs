/** 🗄️ Exactly one browser store may keep drawings: fails when both our database and g1-m20's answer on one origin. See ../🗄️browser-storage-lines.md. */
export const BROWSER_STORE_DATABASES = Object.freeze(["semio-local-documents", "semio-browser-documents"]);

/** ⚖️ The law over the database names an origin holds. */
export function assertOneBrowserStore(names) {
  const answering = BROWSER_STORE_DATABASES.filter(name => names.includes(name));
  if (answering.length > 1) throw new Error(`Two browser stores keep drawings: ${answering.join(" and ")}. Switch one off.`);
  return answering;
}
