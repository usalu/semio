/** 📐 Reads Process SQLite table shapes and exact floating-point columns from the canonical DDL. */
import type { Ieee754Column } from "@semio-tech/framework/io/sqlite-snapshot/ieee754";

export interface ProcessSqliteTableLayout {
  name: string;
  width: number;
  floats: Ieee754Column[];
}

export function processSqliteLayout(sql: string): ProcessSqliteTableLayout[] {
  return [...sql.matchAll(/CREATE TABLE\s+(\w+)\s*\(([^;]+)\);/g)].map((match) => {
    const columns = match[2]!.split(",").map(column => column.trim());
    const floats: Ieee754Column[] = [];
    for (const [index, column] of columns.entries()) {
      if (/^\w+\s+REAL(?:\s|$)/.test(column)) floats.push({ index, width: 64 });
    }
    return { name: match[1]!, width: columns.length, floats };
  });
}
