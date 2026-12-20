import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve, sep } from "node:path";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import { detachDiskImageV1, listDiskImagesV1 } from "../../../💿️image-detach/🟦️.ts";

const protocol = schema.definitions.Protocol.const;

/** 📒️ What the harness did to the images below the private scratch of one settled isolated test. */
export type IsolatedImageTeardownV1 = Readonly<{ root: string; detached: readonly string[]; survivors: readonly string[]; failures: readonly string[] }>;

/** 🔌️ The system the teardown reads and acts through: the image roster and one forced detach by mount. */
export type IsolatedImagePortsV1 = Readonly<{ list: () => readonly Readonly<{ image: string; mounts: readonly string[]; devices: readonly string[] }>[] | undefined; detach: (image: string, mount: string, root: string) => Readonly<{ detached: boolean; message?: string }> }>;

const systemPortsV1: IsolatedImagePortsV1 = {
  list: () => listDiskImagesV1(),
  detach: (image, mount, root) => detachDiskImageV1({ image, mount, root, force: "always" }),
};

/** 🪟️ The physical path of a root, so rows of the kernel roster (always physical) compare equal. */
function physicalV1(root: string): string {
  const absolute = resolve(root);
  try { return realpathSync(absolute); } catch { return absolute; }
}

/** 🔎️ The images attached below a root, deepest backing path first. */
export function imagesBelowV1(root: string, ports: IsolatedImagePortsV1 = systemPortsV1): readonly Readonly<{ image: string; mounts: readonly string[]; devices: readonly string[] }>[] {
  const prefix = physicalV1(root) + sep;
  return [...(ports.list() ?? [])].filter(row => row.image.startsWith(prefix)).sort((left, right) => right.image.length - left.image.length);
}

/** 🧹️ Force-detaches and forgets every image whose backing file lies below the private scratch of one settled isolated test, nested ones first, whatever the test ended with; never throws, what stays attached or fails is returned for the caller to report beside the primary result, and the scratch directory is removed only when nothing stays attached.
 * @see https://ss64.com/mac/hdiutil.html */
export function retireIsolatedTestImagesV1(root: string, ports: IsolatedImagePortsV1 = systemPortsV1): IsolatedImageTeardownV1 {
  const real = physicalV1(root), detached: string[] = [], failures: string[] = [];
  for (let round = 0; round < 3; round++) {
    let rows: ReturnType<typeof imagesBelowV1> = [];
    try { rows = imagesBelowV1(real, ports); } catch (error) { failures.push(String((error as Error)?.message ?? error)); break; }
    if (rows.length === 0) break;
    for (const row of rows) {
      const mount = row.mounts[0] ?? row.devices[0];
      if (mount === undefined) { failures.push(row.image); continue; }
      try {
        const result = ports.detach(row.image, mount, real);
        if (result.detached) detached.push(row.image); else failures.push(row.image + (result.message ? " (" + result.message + ")" : ""));
      } catch (error) { failures.push(row.image + " (" + String((error as Error)?.message ?? error) + ")"); }
    }
  }
  let survivors: readonly string[] = [];
  try { survivors = imagesBelowV1(real, ports).map(row => row.image); } catch (error) { failures.push(String((error as Error)?.message ?? error)); }
  if (survivors.length === 0) { try { rmSync(real, { recursive: true, force: true, maxRetries: 3 }); } catch (error) { failures.push(real + " (" + String((error as Error)?.message ?? error) + ")"); } }
  return { root: real, detached, survivors, failures: [...new Set(failures)] };
}

/** 🗣️ Words what a teardown found, English then German, or nothing when it detached cleanly. */
export function isolatedTeardownFindingV1(teardown: IsolatedImageTeardownV1): string | undefined {
  const lines: string[] = [];
  const fill = (text: string, values: Readonly<Record<string, string>>): string => text.replace(/\{(\w+)\}/gu, (_, key: string) => values[key] ?? "");
  if (teardown.survivors.length > 0) lines.push(["en", "de"].map(language => fill(protocol.messages.survivors[language as "en" | "de"], { count: String(teardown.survivors.length), root: teardown.root, list: teardown.survivors.join(", ") })).join(" / "));
  if (teardown.failures.length > 0) lines.push(["en", "de"].map(language => fill(protocol.messages.failures[language as "en" | "de"], { list: teardown.failures.join("; ") })).join(" / "));
  return lines.length === 0 ? undefined : lines.join("\n");
}

/** 🧬️ Appends a teardown finding to the primary error of a test without replacing it: the same error object is returned, its message gains the bilingual secondary finding. */
export function withSecondaryFindingV1<T>(primary: T, finding: string): T {
  const text = ["en", "de"].map(language => protocol.messages.secondary[language as "en" | "de"].replace("{finding}", finding)).join(" / ");
  if (primary instanceof Error) { try { primary.message += "\n" + text; } catch {} return primary; }
  return Error(String(primary) + "\n" + text, { cause: primary }) as unknown as T;
}

/** 🗂️ Creates the private scratch of one isolated child, below the artifact directory of the parent when it has one (that sandbox also detaches at its own end), else below the temporary directory. */
export function createIsolatedTestScratchV1(env: NodeJS.ProcessEnv = process.env): string {
  const configured = env[protocol.artifactVariable]?.trim(), base = configured ? join(resolve(configured), protocol.scratchRoute) : join(tmpdir(), "semio-" + protocol.scratchRoute);
  mkdirSync(base, { recursive: true });
  return physicalV1(mkdtempSync(join(base, protocol.scratchPrefix)));
}

/** 🛰️ The names of the environment a child needs to put everything it creates into its private scratch. */
export function isolatedTestScratchEnvironmentV1(scratch: string): Readonly<Record<string, string>> { return { [protocol.artifactVariable]: scratch }; }

const issued = new Set<string>();

/** 📝️ Remembers a scratch directory so the end-of-file sentinel can prove nothing stayed attached below it. */
export function recordIsolatedTestScratchV1(scratch: string): void { issued.add(scratch); }

/** 🛑️ The sentinel at the end of a test file: no image stays attached below any scratch an isolated test of this process was given; returns the bilingual finding, or nothing. */
export function isolatedScratchSentinelV1(ports: IsolatedImagePortsV1 = systemPortsV1, scratches: Iterable<string> = issued): string | undefined {
  const lines: string[] = [];
  for (const scratch of scratches) {
    const left = imagesBelowV1(scratch, ports).map(row => row.image);
    if (left.length === 0) continue;
    const text = isolatedTeardownFindingV1({ root: scratch, detached: [], survivors: left, failures: [] });
    if (text !== undefined) lines.push(text);
  }
  return lines.length === 0 ? undefined : lines.join("\n");
}
