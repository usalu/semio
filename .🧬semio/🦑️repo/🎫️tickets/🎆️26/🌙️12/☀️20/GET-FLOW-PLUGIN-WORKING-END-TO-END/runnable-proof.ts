import { createHash } from "node:crypto";
import { readFile, rename, rm, stat, writeFile } from "node:fs/promises";
import { join } from "node:path";

export type CandidateProofBindingV1 = Readonly<{ candidate: string; release: string; manifestPath: string; receiptSha256: string }>;

/** 🔢️ Identifies a computed scalar in the accessible outline. */
export function matchesEvaluatedScalarV1(text: string, label: string, port: string, value: number): boolean {
  const expected = label + " " + port + " " + value;
  return text.split(", ").some((part) => part === expected || part.startsWith(expected + " ("));
}

/** 🖼️ Rejects incomplete browser evidence at the end of capture. */
export function capturedCaseFailureV1(screenshotCaptured: boolean, errors: readonly unknown[], requestFailures: readonly unknown[]): string | undefined {
  if (errors.length || requestFailures.length) return "page or site request error after interaction";
  return screenshotCaptured ? undefined : "acceptance screenshot unavailable";
}

/** 🧾️ Writes evidence only for a successful, error-free first visit against the pinned candidate. */
export async function writeRunnableProofV1(input: Readonly<{
  binding?: CandidateProofBindingV1;
  entry: Readonly<{ case?: unknown; language?: unknown; status?: unknown; errors?: unknown; requestFailures?: unknown }>;
  reportRoot: string;
  reportPath: string;
  screenshotPath: string;
  screenshotCaptured: boolean;
  browserChannel: string;
}>): Promise<string | undefined> {
  const { binding, entry } = input;
  if (!binding || entry.case !== "first-visit" || entry.language !== "en" || entry.status !== "passed" ||
      !Array.isArray(entry.errors) || !Array.isArray(entry.requestFailures) ||
      capturedCaseFailureV1(input.screenshotCaptured, entry.errors, entry.requestFailures)) return undefined;
  const [report, screenshot] = await Promise.all([stat(input.reportPath), stat(input.screenshotPath)]).catch(() => []);
  if (!report?.isFile() || !screenshot?.isFile()) return undefined;
  const [manifestBytes, screenshotBytes] = await Promise.all([readFile(binding.manifestPath), readFile(input.screenshotPath)]);
  if (createHash("sha256").update(manifestBytes).digest("hex") !== binding.receiptSha256) return undefined;
  const output = join(input.reportRoot, "runnable-poc.json");
  const temporary = output + ".new";
  const receipt = {
    candidate: binding.candidate,
    release: binding.release,
    receiptSha256: binding.receiptSha256,
    case: "first-visit",
    language: "en",
    reportPath: input.reportPath,
    screenshotPath: input.screenshotPath,
    screenshotSha256: createHash("sha256").update(screenshotBytes).digest("hex"),
    browserChannel: input.browserChannel,
    completedAt: new Date().toISOString(),
  };
  try {
    await writeFile(temporary, JSON.stringify(receipt, null, 2) + "\n", { flag: "wx" });
    if (createHash("sha256").update(await readFile(binding.manifestPath)).digest("hex") !== binding.receiptSha256) return undefined;
    await rename(temporary, output);
    return output;
  } finally { await rm(temporary, { force: true }); }
}
