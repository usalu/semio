import { csvFormatRows } from "d3-dsv";
import spec from "./large-checks.json" with { type: "json" };

export function largeChecksRows(): string[][] {
  return [["register", "id", "name"], ...Array.from({ length: spec.requirementCount }, (_, index) => {
    const number = String(index + 1).padStart(6, "0");
    return ["requirements", `${spec.idPrefix}${number}`, `Acceptance requirement ${number}`];
  })];
}

export function largeChecksCsv(): string {
  return csvFormatRows(largeChecksRows());
}
