/** 📗️ The workbooks of the command audit. @see ./command-audit-book.py */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const folder = join(import.meta.dir, "../🗑️generated/command-audit/books");
export const book = (name: string): Uint8Array => {
  if (!existsSync(join(folder, name))) {
    mkdirSync(folder, { recursive: true });
    const made = spawnSync(process.env.XLSX_ORACLE_PYTHON ?? "python3", ["-I", join(import.meta.dir, "command-audit-book.py"), folder], { encoding: "utf8", timeout: 120_000 });
    if (made.status !== 0) throw new Error(made.stderr);
  }
  return new Uint8Array(readFileSync(join(folder, name)));
};
export const auditWorkbook = () => book("audit.xlsx");
export const auditFirst: Record<string, string> = { A2: "apple", B11: "42" };
