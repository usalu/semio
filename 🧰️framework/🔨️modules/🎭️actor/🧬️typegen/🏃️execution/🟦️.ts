import { existsSync } from "node:fs";
import { BundleScript } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { seedGeneratedFile } from "../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/🗂️files/🟦️.ts";
import { actorTypegenPlan, actorTypegenTarget } from "../📋️plan/🟦️.ts";
import { publishActorTypegen } from "../📤️publication/🟦️.ts";
import { renderActorTypegenV1 } from "../🖨️render/🟦️.ts";

function cancellationRequested(): boolean {
  const path = process.env.SEMIO_GENERATOR_PREVIEW_CANCEL_FILE;
  return path !== undefined && existsSync(path);
}

/** 🦀️ The bytes of the actor mirror, rendered in this process from the versioned wire schema table: no nested Cargo build, the native `typegen` test checks the same table against the published mirror. */
export function actorTypegenContent(): Buffer {
  if (cancellationRequested()) throw new Error("actor typegen export cancelled");
  return Buffer.from(renderActorTypegenV1());
}

export class TypegenScript extends BundleScript {
  async run(): Promise<void> {
    console.log("framework-actor typegen export started");
    seedGeneratedFile(actorTypegenTarget(this.repoRoot));
    publishActorTypegen(actorTypegenTarget(this.repoRoot), actorTypegenContent(), this.repoRoot);
    console.log(`framework-actor typescript mirror refreshed -> ${actorTypegenTarget(this.repoRoot)}`);
  }
}

export class PreviewGeneratedScript extends BundleScript {
  async run(): Promise<void> {
    console.error("framework-actor typegen preview export started");
    process.stdout.write(`${JSON.stringify(actorTypegenPlan(this.repoRoot, actorTypegenContent()))}\n`);
  }
}
