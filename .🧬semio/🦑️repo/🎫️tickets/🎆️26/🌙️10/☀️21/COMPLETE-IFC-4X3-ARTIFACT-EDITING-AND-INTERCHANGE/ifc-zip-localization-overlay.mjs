import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const reasonBytes = readFileSync(new URL("./ifc-zip-localization-reasons.json", import.meta.url));
if (createHash("sha256").update(reasonBytes).digest("hex") !== "2ef3840d5142b3da33751cdff22566163aa1779fb3eb51f77fcf0157ed60c052") throw Error("ZIP localization reasons changed");
const rows = JSON.parse(reasonBytes.toString("utf8"));
const expectedZip = "0e4019bcfab92c866f5ae1e70f72483b1086e666846cb7fde158bfe38cf87ca1";
const expectedApp = "e214efdb58b091b9c549ee46c43c1c8795ce49fe0025de9e72f3e7b5d0f76d32";
const sha = value => createHash("sha256").update(value).digest("hex");
function replaceOnce(source, before, after) {
  if (source.split(before).length !== 2) throw Error("ZIP localization anchor changed");
  return source.replace(before, after);
}

export function applyZipLocalization(zip, app) {
  if (sha(zip) !== expectedZip || sha(app) !== expectedApp) throw Error("ZIP localization preimage changed");
  const english = Object.fromEntries(rows.map(row => [row.id, row.en]));
  const german = Object.fromEntries(rows.map(row => [row.id, row.de]));
  if (Object.keys(english).length !== rows.length || Object.keys(german).length !== rows.length) throw Error("duplicate ZIP reason");
  const oldClass = "export class IfcZipError extends Error {}\n\nfunction reject(reason: string): never {\n  throw new IfcZipError(\"IFCZIP \" + reason);\n}";
  const nextClass = "export const ifcZipEnglish = " + JSON.stringify(english, null, 2) + " as const;\n" +
    "export type IfcZipReason = keyof typeof ifcZipEnglish;\n" +
    "export class IfcZipError extends Error {\n  constructor(readonly reason: IfcZipReason) { super(\"IFCZIP \" + ifcZipEnglish[reason]); }\n}\n\n" +
    "function reject(reason: IfcZipReason): never {\n  throw new IfcZipError(reason);\n}";
  zip = replaceOnce(zip, oldClass, nextClass);
  for (const row of rows.filter(row => row.id !== "unexpected")) {
    const from = "reject(" + JSON.stringify(row.en) + ")", to = "reject(" + JSON.stringify(row.id) + ")";
    if (!zip.includes(from)) throw Error("missing ZIP reason " + row.id);
    zip = zip.replaceAll(from, to);
  }
  if (/reject\("[^\"]* [^\"]*"\)/.test(zip)) throw Error("unmapped ZIP rejection");
  zip = replaceOnce(zip, "  const magic = source.size >= 4 ? (await view(source, 0, 4, control)).getUint32(0, true) : 0;", "  let magic: number;\n  try { magic = source.size >= 4 ? (await view(source, 0, 4, control)).getUint32(0, true) : 0; }\n  catch (failure) {\n    control.signal?.throwIfAborted();\n    if (/\\.(?:ifczip|zip)$/i.test(name)) throw new IfcZipError(\"unexpected\");\n    throw failure;\n  }");
  zip = replaceOnce(zip, "throw new IfcZipError(failure instanceof Error ? failure.message : String(failure));", "throw new IfcZipError(\"unexpected\");");
  zip = replaceOnce(zip, "    control.signal?.throwIfAborted();\n    throw failure;\n  });", "    control.signal?.throwIfAborted();\n    if (failure instanceof IfcZipError) throw failure;\n    throw new IfcZipError(\"unexpected\");\n  });");
  app = replaceOnce(app, "import { IfcZipError, unwrapIfcFile, writeIfcZip } from \"./ifc-zip.ts\";", "import { IfcZipError, ifcZipEnglish, unwrapIfcFile, writeIfcZip, type IfcZipReason } from \"./ifc-zip.ts\";");
  const marker = "type Label = keyof (typeof labels)[\"en\"];";
  app = replaceOnce(app, marker, marker + "\nconst ifcZipGerman: Record<IfcZipReason, string> = " + JSON.stringify(german, null, 2) + ";");
  app = replaceOnce(app, "else if (failure instanceof IfcZipError) setStatus(kind === \"saving\" ? \"archiveWrite\" : \"archive\", failure.message.replace(/^IFCZIP /u, \"\"));", "else if (failure instanceof IfcZipError) setStatus(kind === \"saving\" ? \"archiveWrite\" : \"archive\", locale === \"de\" ? ifcZipGerman[failure.reason] : ifcZipEnglish[failure.reason]);");
  return { zip, app };
}
