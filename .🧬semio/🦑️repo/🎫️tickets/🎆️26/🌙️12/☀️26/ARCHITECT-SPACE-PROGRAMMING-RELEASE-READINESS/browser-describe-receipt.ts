import { isAbsolute, win32 } from "node:path";
import describeArguments from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🧬️schema/🔣️arguments.json" with { type: "json" };

function safeAbsoluteSnapshot(path: string): boolean {
  return (isAbsolute(path) || win32.isAbsolute(path)) && /^[^\s"';&|<>?*]+$/u.test(path);
}

function issuedLaneRoute(route: RegExpExecArray): boolean {
  const [, root, amount] = route;
  return safeAbsoluteSnapshot(root!) && Number(amount) <= describeArguments.properties.minimumLaneFreeBytes.maximum;
}

/** 🧾️ Recognizes the owned Architect browser description routes. */
export function architectBrowserDescriptorRunV1(command: string): boolean {
  const direct = "repo tools exec --light repo -- dev browser-describe architect";
  if (command === direct) return true;
  const devLaneRoute = /^repo tools exec --light repo -- dev browser-describe architect --snapshot-root=(\S+) --minimum-lane-free=([1-9]\d*)$/u.exec(command);
  if (devLaneRoute) return issuedLaneRoute(devLaneRoute);
  const snapshot = direct + " --snapshot-root=";
  if (command.startsWith(snapshot)) return safeAbsoluteSnapshot(command.slice(snapshot.length));
  const laneRoute = /^repo tools exec --light repo -- components describe architect --profile release --facet browser --snapshot-root (\S+) --minimum-lane-free ([1-9]\d*)$/u.exec(command);
  if (laneRoute) return issuedLaneRoute(laneRoute);
  return /^repo(?: --(?:tool|workers)=[a-z]+)* run workspace:components:release(?: --[-a-z0-9=]+)* -- describe architect --profile release --facet browser(?: --snapshot-sources)?$/u.test(command);
}

const componentPackage = "semio-hub-architect-component";
const sha256 = /^[a-f0-9]{64}$/u;

function record(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value) ? value as Record<string, unknown> : {};
}

/** 🪪️ Reads the build driver's terminal release report line from an owned run log. */
export function architectBrowserReleaseReportV1(runOutput: string): string {
  const reports = [...runOutput.matchAll(/^\s*components describe: (\d+) component\(s\) described from ([a-z]+) bytes; report ([^\r\n]+)$/gmu)];
  const [report] = reports;
  if (reports.length !== 1 || report?.[1] !== "1" || report[2] !== "release") {
    throw new Error("The descriptor run must report exactly one completed release component.");
  }
  return report[3]!.trimEnd();
}

/** 🔏️ Binds the packaged Architect component to the run and its semantic descriptor. */
export function requireArchitectBrowserReleaseBindingV1(leaves: unknown, catalog: unknown, semanticSha256: string): void {
  const builds = Object.values(record(leaves)).map(pass => record(record(pass).components)[componentPackage]).filter(value => value !== undefined);
  const observed = record(builds[0]);
  const { root, sourceTreeDigest } = observed;
  if (builds.length !== 1 || typeof root !== "string" || !sha256.test(root) ||
      typeof sourceTreeDigest !== "string" || !sha256.test(sourceTreeDigest)) {
    throw new Error("The descriptor run must record exactly one Architect component closure.");
  }
  const modules = record(catalog).modules;
  const architect = Array.isArray(modules) ? modules.map(record).filter(row => row.pluginId === "architect") : [];
  const receipt = record(architect[0]?.receipt);
  if (architect.length !== 1 || receipt.profile !== "release" || receipt.provenanceSha256 !== root ||
      receipt.sourceTreeDigest !== sourceTreeDigest || !sha256.test(semanticSha256) ||
      receipt.semanticDescriptorSha256 !== semanticSha256) {
    throw new Error("The packaged Architect component differs from the verified release run or semantic descriptor.");
  }
}
