#!/usr/bin/env repo
/** 🏃️ Shared playbook artifact package router. */
import { runArtifactRustPackageMain } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
if (process.argv[2] === "generation-root-policy") {
  const { proceduralGenerationRootSelfTests } = await import("../../🧬️generation/🧪️tests/🔬️procedural-generation-root/🟦️.ts");
} else {
  await runArtifactRustPackageMain(import.meta.dirname, "semio-framework-artifact-playbook-playbook");
}
