#!/usr/bin/env repo
import {withStaticProducerDispatchV1} from "../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️static-dispatch/🟦️.ts";
import type {ArtifactPublicationOptions} from "../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import { isMainModuleV1 } from "../../../⚙️runtime/🏁️main/🟦️.ts";
import {verifyProducedWasmPackageV1, buildAdmittedWasmWebV1} from "../../../🏃️process/📦️packages/🟦️typescript/📦️artifacts/🕸️wasm-build/🟦️.ts";
import { buildBudgetMs } from '../../../🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts';
import { scriptCompilerAdmissionControlV1 } from '../../../🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts';
import { receiveScriptProcessInvocation } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolve } from "node:path";
import { runNativeCargoTestsV1 } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️cargo/🟦️.ts";
import { resolveTestLevel } from "../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
/** 🦀️ `@semio-tech/framework-editor-rs` router: `repo ./📜️script.ts wasm`. */

import { BundleScript, ScriptRouter } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runOwnedErrorScript } from "../../🧪️tests/🔬️rust-package-commands/🟦️.ts";

export class WasmScript extends BundleScript {
  async run(_segments:string[]=[],onPublished?:ArtifactPublicationOptions["onPublished"]): Promise<void> {
    const control=scriptCompilerAdmissionControlV1(this.invocation,"wasm:build",buildBudgetMs());await withStaticProducerDispatchV1(this.invocation,control,onPublished,(actual,published)=>buildAdmittedWasmWebV1({onPublished:published,producer:"browser-canvas",invocation:this.invocation,consume:verifyProducedWasmPackageV1,control:actual,
      rsDir: this.root,
      componentDir: resolve(this.root, "../../🧩️component/📦️packages/🦀️rust"),
      logPrefix: "framework/editor/rs",
      wasmBaseName: "framework_editor",
      pkg: {
        name: "@semio-tech/framework-editor-rs",
        files: ["framework_editor_bg.wasm", "framework_editor.js", "framework_editor.d.ts", "framework_editor_bg.wasm.d.ts"],
        main: "framework_editor.js",
        module: "framework_editor.js",
        types: "framework_editor.d.ts",
      },
    }));
  }
}

class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments);
    await runNativeCargoTestsV1({ manifestPath: resolve(this.root, "Cargo.toml"), packages: ["semio-framework-editor"], cwd: this.root, extraArgs: rest });
  }
}

/** 🧫️ Runs the complete shared owner corpus and independent oracle. */
class OwnedErrorScript extends BundleScript {
  async run(segments:string[]): Promise<void> {
    await runOwnedErrorScript({ root: this.root, repoRoot: this.repoRoot, invocation: this.invocation }, segments);
  }
}

const router = new ScriptRouter(import.meta.dirname).register("test-owned-error",OwnedErrorScript).register("wasm", WasmScript).register("test", TestScript);

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "wasm" }));
