import { mkdir, rename, writeFile } from "node:fs/promises";
import { dirname } from "node:path";

export type AxeReportV1 = { browser: string; publicationManifestSha256: string; scope: string; status: "running" | "complete" | "failed"; reports: unknown[]; errors: string[] };
/** 🧾️ Replaces the report only after the complete checkpoint has been written. */
export async function writeAxeReportV1(path: string, report: AxeReportV1, ports = { mkdir, rename, writeFile }): Promise<void> {
  await ports.mkdir(dirname(path), { recursive: true });
  const temporary = path + ".tmp-" + process.pid;
  await ports.writeFile(temporary, JSON.stringify(report, null, 2));
  await ports.rename(temporary, path);
}
