import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { writeGeneratedFileIfChanged } from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🗂️files/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { renderWgpuPackageArtifacts } from "../../📽️projection/🟦️.ts";

const repoRoot = findWorkspaceRoot();

/** 🧵️ Renders the frame worker through the schema-owned package projection. */
export async function renderFrameWorker(bundleRoot: string): Promise<{ path: string; content: string }> {
  return (await renderFrameWorkerArtifacts(bundleRoot))[0]!;
}

/** 👷️ Renders the frame and plugin-store workers from the same closed producer. */
export async function renderFrameWorkerArtifacts(bundleRoot: string): Promise<readonly { path: string; content: string }[]> {
  const paths = ["../../🎞️frame-worker/🤖️generated/🟨️.js", "../../👷️plugin-store-worker/🤖️generated/🟨️.js"].map(path => join(bundleRoot, path));
  const nodes = (await renderWgpuPackageArtifacts(repoRoot, { producerTarget: "@semio-tech/framework-renderer-wgpu:generate-frame-worker" })).nodes;
  return paths.map(path => {
    const artifact = nodes.find(node => resolve(repoRoot, node.path) === resolve(path));
    if (!artifact) throw new Error("WGPU package projection omitted worker artifact: " + path);
    return { path, content: artifact.content };
  });
}

export async function generateFrameWorker(bundleRoot: string): Promise<void> {
  const artifacts = await renderFrameWorkerArtifacts(bundleRoot);
  requireFrameWorkerCarrierCensus(artifacts[0]!.content);
  for (const artifact of artifacts) writeGeneratedFileIfChanged(artifact.path, artifact.content);
}

/** 🔐️ Rejects shipped worker bytes that retain the deleted bearer/query socket carrier. */
export function checkFrameWorkerCarrierCensus(bundleRoot: string): void {
  const workerJs = join(bundleRoot, "../../🎞️frame-worker/🤖️generated/🟨️.js");
  if (!existsSync(workerJs)) throw new Error("🎞️frame-worker.js is missing");
  requireFrameWorkerCarrierCensus(readFileSync(workerJs, "utf8"));
}

function requireFrameWorkerCarrierCensus(deployed: string): void {
  const normalized = deployed.toLowerCase();
  const forbidden = ["/directory/ws?token=", "?token=", "?access_token=", "access_token", "authorization", "bearer ", "credential", "this.token = token", "set_token(", "hub_token", "s_user", "vite_s_user", "s_hub_url", "sessionstorage", "document.cookie"];
  const withoutExplicitOmission = deployed.replace(/\bcredentials\s*:\s*(?:"omit"|'omit')(?=\s*[,}])/gu, "").toLowerCase();
  const residue = forbidden.filter((text) => (text === "credential" ? withoutExplicitOmission : normalized).includes(text));
  if (residue.length) throw new Error(`🎞️frame-worker.js retains legacy credential carriers: ${residue.join(", ")}`);
  for (const required of ["semioWgpuWorkerBootstrap", "duplicate-boot", "InteractiveWorkerScheduler"]) if (!deployed.includes(required)) throw new Error(`🎞️frame-worker.js lacks production worker marker ${required}`);
}

export async function checkFrameWorker(bundleRoot: string): Promise<void> {
  checkFrameWorkerCarrierCensus(bundleRoot);
  for (const artifact of await renderFrameWorkerArtifacts(bundleRoot)) if (!existsSync(artifact.path) || readFileSync(artifact.path, "utf8") !== artifact.content) throw new Error("WGPU worker is missing or stale; run the generate-frame-worker target: " + artifact.path);
}
