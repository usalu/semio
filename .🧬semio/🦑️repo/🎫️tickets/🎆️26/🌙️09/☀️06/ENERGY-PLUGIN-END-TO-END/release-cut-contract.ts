import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import contract from "./release-cut-contract.json" with {type: "json"};
import {releaseExampleFindings} from "./release-cut-examples.ts";

/** 🧷️ Checks the source landmarks associated with the known release regressions. */
export async function releaseCutFindings(root: string, currentEnergy = false, sitePublisher = false): Promise<string[]> {
  const findings: string[] = [];
  const checks = [...contract.checks,
    ...(currentEnergy ? contract.currentEnergyChecks : []),
    ...(sitePublisher ? contract.sitePublisherChecks : []),
  ];
  for (const {path, markers} of checks) {
    const source = (await readFile(resolve(root, path), "utf8")).replaceAll("\r\n", "\n");
    for (const marker of markers) {
      if (!source.includes(marker)) findings.push(`${path}: ${marker}`);
    }
  }
  for (const {source, mount, module} of contract.conditionalModules) {
    if ((await readFile(resolve(root, source), "utf8")).includes(mount) && !await Bun.file(resolve(root, module)).exists()) {
      findings.push(`${source}: mounted source missing at ${module}`);
    }
  }
  const site = JSON.parse(await readFile(resolve(root, contract.site.path), "utf8"));
  if (JSON.stringify(site.engines) !== JSON.stringify(contract.site.engines)) {
    findings.push(`${contract.site.path}: expected engines ${contract.site.engines.join(", ")}`);
  }
  if (currentEnergy) {
    findings.push(...await releaseExampleFindings(root));
    const channelFiles = [contract.appChannel.typescript, contract.appChannel.rust];
    const [typescript, rust] = await Promise.all(channelFiles.map(path => readFile(resolve(root, path), "utf8")));
    const version = typescript.match(/^export const APP_CHANNEL_VERSION = ([1-9][0-9]*);/mu)?.[1];
    const guestVersion = rust.match(/^pub const CHANNEL_VERSION: u32 = ([1-9][0-9]*);/mu)?.[1];
    if (!version || version !== guestVersion || Number(version) > 0xffff_ffff) {
      findings.push(`App channel differs: TypeScript ${version ?? "missing"}, Rust ${guestVersion ?? "missing"}`);
    } else console.log(`Matched TypeScript and Rust app channel ${version}`);
  }
  return findings;
}

if (import.meta.main) {
  const root = resolve(process.argv[2] ?? ".");
  const findings = await releaseCutFindings(root, process.argv.includes("--current-energy"), process.argv.includes("--site-publisher"));
  if (findings.length) {
    console.error(findings.join("\n"));
    process.exitCode = 1;
  } else console.log(`Release-cut source landmarks verified in ${root}`);
}
