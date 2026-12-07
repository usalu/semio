#!/usr/bin/env repo
import { receiveScriptProcessInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { runCargo } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import { runAdmittedCargoPackageTestsV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { BundleScript, ScriptRouter } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { GenerateScript, PreviewGeneratedScript, CheckGeneratedScript, GenerateSchemaIndexScript, PreviewSchemaIndexScript, ColdReferenceTestScript, staleSchemaIndexShardsV1 } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";


class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runAdmittedCargoPackageTestsV1(["semio-os-kernel-dsl-derive"], this.repoRoot, this.invocation, rest);
  }
}

class ExportTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await runCargo(["test", "--manifest-path", "Cargo.toml", "--lib", "facade_exports_match_registered_macros", ...segments], this.root);
  }
}

class ExportSourceTestScript extends BundleScript {
  async run(): Promise<void> { await import("../../🧪️tests/📤️macro-exports/🟦️.ts"); }
}

class SourceAuthorityTestScript extends BundleScript {
  async run(): Promise<void> { await import("../../🧪️tests/🛂️mutation-source-authority/🟦️.ts"); }
}

/** ✅️ Fails per shard: names every shard that is missing, outdated or owned by no root. */
class CheckSchemaIndexScript extends BundleScript {
  async run(): Promise<void> {
    const stale = staleSchemaIndexShardsV1(this.repoRoot);
    if (stale.length > 0) throw new Error(`schema document index shards are stale: ${stale.join(", ")}; run repo run @semio-tech/dsl-derive-rs:generate-schema-index`);
    console.log("schema-document-index: fresh");
  }
}

class SchemaIndexSourceTestScript extends BundleScript {
  async run(): Promise<void> { await import("../../🧪️tests/🗂️schema-document-index/🟦️.ts"); }
}


const router = new ScriptRouter(import.meta.dirname).register("generate", GenerateScript).register("preview-generated", PreviewGeneratedScript).register("check-generated", CheckGeneratedScript).register("generate-schema-index", GenerateSchemaIndexScript).register("schema-index", PreviewSchemaIndexScript).register("check-schema-index", CheckSchemaIndexScript).register("test-schema-index-source", SchemaIndexSourceTestScript).register("test", TestScript).register("test-exports", ExportTestScript).register("test-exports-source", ExportSourceTestScript).register("test-source-authority-source", SourceAuthorityTestScript).register("test-cold-reference",ColdReferenceTestScript);
if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "test" }));