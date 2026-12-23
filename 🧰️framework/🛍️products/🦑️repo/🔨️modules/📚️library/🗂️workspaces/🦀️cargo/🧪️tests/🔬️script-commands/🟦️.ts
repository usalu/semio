import { join, isAbsolute } from "node:path";
import { existsSync, lstatSync, readFileSync } from "node:fs";
import { playgroundClosureRootsV1, runtimeInputAdmissionV1 } from "../../../../🕸️dependencies/🧩️runtime/🟨️.mjs";
import { Script, createIssuedResourceControlV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { cargoLockAffectedOwnersV1, refreshCargoLocksAfterDependencyEditV1 } from "../../🔒️lock/🟦️.ts";
import { getWorkspaceRoot } from "../../../🟦️.ts";
import { publishCargoWorkspaceMemberships, cargoRepositoryPackages, cargoMembershipFindingsV1 } from "../../🟦️.ts";
import { cargoMembershipReportV1, sayCargoMembershipFindingsV1 } from "../../🧭️membership/🟦️.ts";



/** 🔐️ Regenerates, in one transaction, every lock a dependency edit made stale: `locks --manifest <crate manifest>...` names the workspaces that reach the edited manifests and refreshes each lock (receipt-checked, so a current lock costs nothing); `locks --manifest ... --plan` only lists them.
 * @see ../../🔒️lock/🟦️.ts */
export class LocksScript extends Script {
  async run(args: string[]): Promise<void> {
    const plan = args.includes("--plan"), manifests = args.filter(arg => arg !== "--plan" && arg !== "--manifest");
    if (!args.includes("--manifest") || !manifests.length || manifests.some(path => !path.endsWith("Cargo.toml"))) throw new Error("locks --manifest <Cargo.toml>... [--plan]");
    const root = getWorkspaceRoot();
    if (plan) { for (const owner of cargoLockAffectedOwnersV1(root, manifests)) console.log(`[cargo-locks] ${owner.manifest}`); return; }
    for (const manifest of await refreshCargoLocksAfterDependencyEditV1(root, manifests, process.env, createIssuedResourceControlV1(this.invocation, "cargo:locks-refresh", 0) as never)) console.log(`[cargo-locks] ${manifest} current`);
  }
}

/** 📣️ Verifies with typed findings, checks or publishes current native owner membership through its authored regular-manifest recipe. */
export class MembersScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length === 1 && args[0] === "--verify" || args.length === 2 && args[0] === "--verify" && args[1] === "--json") {
      const report = cargoMembershipReportV1(cargoMembershipFindingsV1(getWorkspaceRoot()));
      if (args[1] === "--json") console.log(JSON.stringify(report)); else sayCargoMembershipFindingsV1(report.findings);
      if (report.findings.length) throw new Error(`Cargo workspace membership drifted: ${report.findings.length} finding(s); regenerate with \`repo run @semio-tech/cargo-workspaces:members-write\``);
      return;
    }
    if (args.length !== 1 || !["--check", "--write"].includes(args[0]!)) throw new Error("members --check|--write|--verify [--json]");
    for (const { owner, changed } of publishCargoWorkspaceMemberships(getWorkspaceRoot(), args[0] === "--write" ? "write" : "check")) {
      console.log(`[cargo-members] ${owner.manifest} ${changed ? "published" : "current"}`);
    }
  }
}


export class RuntimeInputScript extends Script {
  async run(args: string[]): Promise<void> {
    if(args.length!==1)throw new Error("runtime-input-check requires one source request");
    const request=JSON.parse(Buffer.from(args[0]!,"base64").toString("utf8"));
    if(!request || typeof request!=="object" || Object.keys(request).some(k=>!["component","appScoped","guests","sources"].includes(k)) || typeof request.component!=="string" || typeof request.appScoped!=="boolean" || !Array.isArray(request.sources) || request.sources.some((path:unknown)=>typeof path!=="string" || isAbsolute(path) || path.split("/").includes("..") || path.includes("\\")))throw new Error("Invalid selected runtime input request");
    const components=cargoRepositoryPackages(getWorkspaceRoot()).flatMap(pkg=>{const document=Bun.TOML.parse(readFileSync(join(getWorkspaceRoot(),pkg.manifest),"utf8")) as any,metadata=document.package?.metadata;if(!["plugin","extension"].includes(metadata?.semio?.["component-kind"]))return [];const row=metadata.semio;return [{...row,pluginId:metadata.component.package.slice(6),dependsOn:[...(row.extends?[row.extends]:[]),...(row["depends-on"]??[])]}];});
    const admission=runtimeInputAdmissionV1(components,playgroundClosureRootsV1({pluginId:request.component,guests:request.guests,...(request.appScoped&&request.guests===undefined?{app:request.component}:{})}),request.sources,(path:string)=>{let current=getWorkspaceRoot();for(const part of path.split("/").filter(Boolean)){current=join(current,part);if(!existsSync(current) || lstatSync(current).isSymbolicLink())return false;}return lstatSync(current).isFile();});
    if(admission.status!=="admitted")throw new Error(`Selected runtime input refused: ${JSON.stringify(admission.missing)}`);
    console.log(`[runtime-input] ${request.component} ${admission.selected.length} admitted components`);
  }
}
export class CapabilityContractScript extends Script {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("capability-contract-check accepts no overrides");
    const { runCargoCapabilityContributionOracleChecks, runCargoCapabilityPhysicalChecks, runCargoManifestOwnerRowLawV1, runCargoManifestParseLawV1 } = await import("../../🧩️capabilities/🧪️tests/🟦️.ts");
    console.log(`cargo capability contract: ${runCargoCapabilityContributionOracleChecks() + runCargoCapabilityPhysicalChecks()} laws`);
    console.log(`cargo manifests parsing without duplicate keys: ${runCargoManifestParseLawV1(getWorkspaceRoot())}`);
    console.log(`crate manifests without a build owner row: ${runCargoManifestOwnerRowLawV1(getWorkspaceRoot())}`);
  }
}
