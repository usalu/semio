/** 🧬️ Forms app configuration. */
export interface FormsConfig {
  /** 🤝️ @state config Host contribution projection. */
  contributionsJson: string;
  /** 🔍️ @state config Summary of the file waiting to be imported. */
  importPreview?: string;
  /** 📥️ @state config Read content of the file waiting to be imported. */
  importDocument?: string;
  /** 🧭️ @state config Screen the read-only viewer shows. */
  viewerScreen?: number;
  /** 📄️ @state config Part of that screen. */
  viewerPage?: number;
  /** 🔭️ @state config Text the document tree is filtered by. */
  outlineSearch?: string;
}

export class formsFormsConfigGuardRefusal extends Error {
  readonly at: string;readonly why: string;
  constructor(at: string, why: string) { super(`${at}: ${why}`);this.at=at;this.why=why; }
}

export function parseFormsConfig(value: unknown, at = "$"): FormsConfig {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new formsFormsConfigGuardRefusal(at, "value is not an object");
  const row = value as Record<string, unknown>;
  if (typeof row.contributionsJson !== "string") throw new formsFormsConfigGuardRefusal(`${at}.contributionsJson`, "value is not a string");
  for (const name of ["importPreview", "importDocument", "outlineSearch"] as const) if (row[name] !== undefined && typeof row[name] !== "string") throw new formsFormsConfigGuardRefusal(`${at}.${name}`, "value is not a string");
  for (const name of ["viewerScreen", "viewerPage"] as const) if (row[name] !== undefined && !(Number.isInteger(row[name]) && (row[name] as number) >= 0 && (row[name] as number) <= 0xffffffff)) throw new formsFormsConfigGuardRefusal(`${at}.${name}`, "value is not an unsigned integer");
  return { ...(row.viewerScreen === undefined ? {} : { viewerScreen: row.viewerScreen as number }), ...(row.viewerPage === undefined ? {} : { viewerPage: row.viewerPage as number }), contributionsJson: row.contributionsJson, ...(row.importPreview === undefined ? {} : { importPreview: row.importPreview as string }), ...(row.importDocument === undefined ? {} : { importDocument: row.importDocument as string }), ...(row.outlineSearch === undefined ? {} : { outlineSearch: row.outlineSearch as string }) };
}
