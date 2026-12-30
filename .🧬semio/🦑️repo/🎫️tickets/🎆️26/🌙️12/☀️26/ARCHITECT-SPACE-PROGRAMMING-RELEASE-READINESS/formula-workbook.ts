import { strFromU8, strToU8, unzipSync, zipSync } from "fflate";
import { createRegisterWorkbook } from "./workbook-import.ts";

/** 🧮️ One existing register's name is computed but has no cached formula result. */
export function createUncachedFormulaWorkbook(id: string): Uint8Array {
  const files = unzipSync(createRegisterWorkbook(id, "placeholder"));
  const path = "xl/worksheets/sheet1.xml";
  const xml = strFromU8(files[path]);
  const replacement = '<c r="C2"><f>CONCAT("Formula"," room")</f></c>';
  const updated = xml.replace(/<c r="C2"[^>]*>[\s\S]*?<\/c>/, replacement);
  if (updated === xml) throw new Error("formula workbook cell missing");
  files[path] = strToU8(updated);
  return zipSync(files);
}
