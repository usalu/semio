#!/usr/bin/env repo
/** 🎨️ `@semio-tech/framework-renderer-react` task router. */

import { createIssuedResourceControlV1 } from "@semio-tech/process/routing";
import { typecheckAdmittedProjectV1 } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🟦️typescript/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { resolveTestLevel } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { runCmd } from "@semio-tech/process/execution";
import { runVitest } from "@semio-tech/process/vitest";
import { BundleScript, ScriptRouter } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { runScriptMain } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../../../🔨️modules/⚙️runtime/🏁️main/🟦️.ts";

/** 🔮️ Runs one engine-owned oracle suite; the oracles live below the engine, not in this host package. */
const runOracleSuite = (repoRoot: string, name: string, oracle?: string): void => runCmd(process.execPath, ["test", join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests", name, "🟦️.ts"), ...(oracle ? ["-t", oracle] : [])], { cwd: repoRoot });

/** 👥️ Verifies canonical viewport presence on actual mounted generic Canvas2d and World3d hosts. */
class ViewportPresenceCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("viewport-presence-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧱️elements/👕️canvas-presence/🧪️tests/✏️text-carets/🟦️.tsx", "../../../../🧱️elements/👕️canvas-presence/🧪️tests/🔬️unit/🟦️.ts", "../../../../🧱️elements/📐️Canvas2dHost/🧪️tests/👕️peer-presence/🟦️.tsx", "../../../../🧪️tests/🖱️world3d-interaction/🟦️.tsx", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
/** 🔂️ Executes the turn-settle continuation laws: owed grace, queued host-call yield, progress hand-off and quiescence. */
class SettleContinuationsCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("settle-continuations-check accepts no arguments");
    await runVitest(this.root, ["../../../../🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx", "--silent=false", "--reporter=verbose", "--testNamePattern=submitPluginTurn \\(TurnScheduler-backed"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
/** 📬️ Executes original diagnostic command identity, replay, progress and before-ACK terminal laws. */
class OperationDiagnosticHostCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("operation-diagnostic-host-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx", "--silent=false", "--reporter=verbose", "--testNamePattern=typed-operation diagnostic|routes a foreign typed-operation|bounds parked typed-operation"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
class TestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const { rest } = resolveTestLevel(segments, "quick");
    await runVitest(this.root, rest, "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🧾️ Executes the exact-u64 completion and causal publication interleaving laws. */
class CausalInputPublicationCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("causal-input-publication-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/⌨️causal-input-publication/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🎬️ Executes exact owner/Store/target/action admission and mounted Table/Tree recovery laws. */
class RowActionAdmissionCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("row-action-admission-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🎬️row-action-admission/🟦️.tsx", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 📍 Executes exact document-scope and newly-created session handoff laws. */
class DocumentOpeningScopeCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("document-opening-scope-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🚪️opening/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🔗️ Executes the registered AgentBridge codec and inference-state laws. */
class AgentBridgeCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("agent-bridge-check accepts no arguments");
    runCmd(process.execPath, ["test", join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🧪️tests/🟦️.test.ts")], { cwd: this.repoRoot });
    process.env.SEMIO_TEST_LEVEL = "long";
    process.env.SEMIO_INCLUDE_AGENT_BRIDGE = "1";
    await runVitest(this.root, ["--run", "--silent=false"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🔏️ Proves document archive ownership against neutral fixtures and an independent SQLite oracle. */
class DocumentArchiveOwnershipCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("document-archive-ownership-check accepts no arguments");
    runCmd(process.execPath, ["test", join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🔏️archive-owner/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
  }
}

class TypecheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    await typecheckAdmittedProjectV1({ workspace: this.repoRoot, invocation: this.invocation, control:createIssuedResourceControlV1(this.invocation,"typecheck:entry",0), cwd: this.root, project: "tsconfig.json", owner: "renderer-react:typescript", args: segments, timeoutMs: 120_000 });
  }
}

/** 🎥️ Executes the typed InteractionState tutorial capture, diff, and playback laws. */
class TutorialInteractionCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("tutorial-interaction-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(
      this.root,
      [
        "../../../../🧪️tests/🗃️shell-store-reducer/🟦️.ts",
        "--silent=false",
        "--reporter=verbose",
        "--testNamePattern=interaction recording|decodes the bounded actor interaction capture|captures the observed typed interaction|plays full and sparse typed selections|projects tutorial selection playback|records comma-bearing selection|APPLY_TUTORIAL_UI_SNAPSHOT restores",
      ],
      "../../🧪️tests/🎚️config/🟦️.ts",
    );
  }
}

/** 🌊️ Executes the shared Flow browser runtime and mounted React session-retirement laws. */
class FlowBrowserRuntimeCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("flow-browser-runtime-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(
      this.root,
      [
        "../../../../🧪️tests/🧶️node-graph-hosts/🟦️.ts",
        "--silent=false",
        "--reporter=verbose",
        "--testNamePattern=retains one shared Flow browser runtime|retires a graph host unmounted before its open reply",
      ],
      "../../🧪️tests/🎚️config/🟦️.ts",
    );
  }
}

/** 🌱️ Executes the retained artifact-creation progress, cancellation and accessibility laws. */
class ArtifactCreationProgressCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("artifact-creation-progress-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(
      this.root,
      ["../../../../🧪️tests/🔬️artifact-creation-ready-opening/🟦️.ts", "--silent=false", "--reporter=verbose"],
      "../../🧪️tests/🎚️config/🟦️.ts",
    );
    process.env.SEMIO_INCLUDE_BACKBONE_WORKER = "1";
    await runVitest(
      this.root,
      [join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts"), "--silent=false", "--reporter=verbose", "--testNamePattern=space artifact creation owner"],
      "../../🧪️tests/🎚️config/🟦️.ts",
    );
  }
}
class DirectoryHomeBootstrapCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("directory-home-bootstrap-check accepts no arguments");
    runOracleSuite(this.repoRoot, "🔮️directory-and-hub-oracles", "directory-home-bootstrap-oracle");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/📇️directory-home-bootstrap/🟦️.tsx"], "../../🧪️tests/🎚️config/🟦️.ts");
    await runVitest(this.root, ["../../../../🧪️tests/🔌️plugin-runtime-suite/🟦️.tsx", "--testNamePattern=validates fixed result page authority and preserves document and download effects|hands one completion its own effects"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
/** 🔐️ Proves the browser-facing hub sign-in contract and the end-user spaces surface: the fixture
 * schemas, the closed refusal tables, the local-only connection book, and both panes under a fake
 * hub transport speaking `📓️au1-hub-auth-sessions-and-rate-limit.md` §1's real wire. */
class HubSignInSpacesCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("hub-sign-in-spaces-check accepts no arguments");
    runOracleSuite(this.repoRoot, "🔮️directory-and-hub-oracles", "hub-auth-contract-oracle");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(
      this.root,
      ["../../../../🧱️elements/🔐️HubSignIn/🧪️tests/🧩️component/🟦️.tsx", "../../../../🧱️elements/🏘️SpaceBrowser/🧪️tests/🧩️component/🟦️.tsx", "../../../../🧱️elements/🤖️AgentDelegations/🧪️tests/🧩️component/🟦️.tsx", "--silent=false", "--reporter=verbose"],
      "../../🧪️tests/🎚️config/🟦️.ts",
    );
  }
}
class DirectoryInviteCapabilityCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("directory-invite-capability-check accepts no arguments");
    runOracleSuite(this.repoRoot, "🔮️directory-and-hub-oracles", "directory-invite-capability-oracle");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🏛️space-administration/🟦️.tsx"], "../../🧪️tests/🎚️config/🟦️.ts");
    process.env.SEMIO_INCLUDE_BACKBONE_WORKER = "1";
    await runVitest(this.root, [join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts"), "--testNamePattern=backbone-worker space administration"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
class ScopedPresenceCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("scoped-presence-check accepts no arguments");
    runOracleSuite(this.repoRoot, "🔮️directory-and-hub-oracles", "scoped-presence-oracle");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/👥️scoped-presence/🟦️.tsx"], "../../🧪️tests/🎚️config/🟦️.ts");
    process.env.SEMIO_INCLUDE_BACKBONE_WORKER = "1";
    await runVitest(this.root, [join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🟦️.ts"), "--testNamePattern=backbone-worker scope-safe presence"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
/** 🖱️ Executes the mounted `World3dHost` gesture laws next to their language-neutral Node twin. */
/** 🔀️ Executes the surface-role/mode switching laws over the language-neutral switching fixture. */
class SurfaceSwitchCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("surface-switch-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🔀️surface-switch/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🎯️ Executes the Input Causality Ledger laws over the pure `ShellHost/input-ledger` module. */
class InputLedgerCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("input-ledger-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🎯️input-ledger/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** ⌨️ Executes the window-scope laws over the language-neutral dock-seed/chord-owner fixture. */
class WindowScopeCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("window-scope-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/⌨️window-scope/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** ⏪️ Executes the history key-route laws (Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y under overrides and focus) over the language-neutral fixture. */
class HistoryKeyRouteCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("history-key-route-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/⌨️history-key-route/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 🛠️ Executes the mode tool shortcut laws (bare key, modifiers, editable focus, mode switch, duplicate keys) over the language-neutral fixture. */
class ToolShortcutsCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("tool-shortcuts-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🛠️tool-shortcuts/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

/** 📌️ Runs the view-state carriage laws: contributions are not a view-state field, and `panelJson`
 * is the one long field, bounded at the schema capacity. */
class ViewStateCarriageCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("view-state-carriage-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/📌️view-state-carriage/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

class World3dInteractionCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("world3d-interaction-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧪️tests/🖱️world3d-interaction/🟦️.tsx", "../../../../🧪️tests/🎯️world3d-pick-bounds/🟦️.ts", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
    runOracleSuite(this.repoRoot, "🔮️world3d-gesture-oracles");
  }
}

/** 📏️ Executes the mounted World3d modelling layer (annotations, heatmap legend, pick filter, section plane, highlight tokens). */
class World3dModellingCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("world3d-modelling-check accepts no arguments");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧱️elements/🌐️World3dHost/🧪️tests/📏️modelling/🟦️.tsx", "--silent=false", "--reporter=verbose"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}
/** 🪪️ Runs the retained-surface-host laws: the framework-free twin over the language-neutral fixture,
 * then the React half that witnesses DOM identity and the single attach. */
class SurfaceRetentionCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length !== 0) throw new Error("surface-retention-check accepts no arguments");
    runOracleSuite(this.repoRoot, "🔮️surface-retention-oracle");
    process.env.SEMIO_TEST_LEVEL = "long";
    await runVitest(this.root, ["../../../../🧱️elements/🗣️Interpreter/🟦️.tsx", "../../../../🧪️tests/🚧️hidden-tab-surfaces/🟦️.ts", "--silent=false", "--reporter=verbose", "-t", "retained surface host|sibling reconciliation keys"], "../../🧪️tests/🎚️config/🟦️.ts");
  }
}

//#region 🔖️LintScript
const REGION_BALANCE_FILES = ["../../🟦️.tsx"] as const;

/** 🧭️Counts unmatched `//#region` / `//#endregion` markers per file — a typo'd region silently corrupts the file's canonical structure. */
function collectRegionBalanceViolations(root: string): string[] {
  const violations: string[] = [];
  for (const name of REGION_BALANCE_FILES) {
    const text = readFileSync(join(root, name), "utf8");
    const opens = (text.match(/#region\b/g) ?? []).length;
    const closes = (text.match(/#endregion\b/g) ?? []).length;
    if (opens !== closes) {
      violations.push(`${name}: ${opens} #region marker(s) vs ${closes} #endregion marker(s)`);
    }
  }
  return violations;
}

/** 🧭️Every host registered in `COMPONENT_SCENE_HOSTS` must have exactly one `export function XxxHost(...: ComponentSceneHostProps)` in `🟦️.tsx` — the contract the host registry table dispatches against. */
function collectHostSignatureViolations(root: string): string[] {
  const violations: string[] = [];
  const text = readFileSync(join(root, "../../🟦️.tsx"), "utf8");
  const registryNames = [...text.matchAll(/lazyHost\(\(\) => Promise\.resolve\(\{ ([A-Z][A-Za-z0-9]*Host) \}\), "\1"\)/g)].map((m) => m[1]!);
  const hostExportCounts = new Map<string, number>();
  for (const m of text.matchAll(/^export function ([A-Z][A-Za-z0-9]*Host)\([^)]*: ComponentSceneHostProps\)/gm)) {
    hostExportCounts.set(m[1]!, (hostExportCounts.get(m[1]!) ?? 0) + 1);
  }
  for (const name of registryNames) {
    const count = hostExportCounts.get(name) ?? 0;
    if (count === 0) {
      violations.push(`🟦️.tsx: no exported component matching ${name}(...: ComponentSceneHostProps)`);
    } else if (count > 1) {
      violations.push(`🟦️.tsx: multiple ${name} exports matching the host contract`);
    }
  }
  return violations;
}

class LintScript extends BundleScript {
  run(_segments: string[]): void {
    const violations = [...collectRegionBalanceViolations(this.root), ...collectHostSignatureViolations(this.root)];
    if (violations.length === 0) {
      console.log("framework-renderer-react: region/host-contract lint passed");
      return;
    }
    console.error(`framework-renderer-react: found ${violations.length} lint violation(s):`);
    for (const v of violations) console.error(`  ${v}`);
    process.exit(1);
  }
}
//#endregion 🔖️LintScript

const router = new ScriptRouter(fileURLToPath(new URL(".", import.meta.url)))
  .register("operation-diagnostic-host-check", OperationDiagnosticHostCheckScript)
  .register("settle-continuations-check", SettleContinuationsCheckScript)
    .register("test", TestScript)
  .register("viewport-presence-check", ViewportPresenceCheckScript)
  .register("lint", LintScript)
  .register("typecheck", TypecheckScript)
  .register("document-archive-ownership-check", DocumentArchiveOwnershipCheckScript)
  .register("causal-input-publication-check", CausalInputPublicationCheckScript)
  .register("row-action-admission-check", RowActionAdmissionCheckScript)
  .register("tutorial-interaction-check", TutorialInteractionCheckScript)
  .register("flow-browser-runtime-check", FlowBrowserRuntimeCheckScript)
  .register("artifact-creation-progress-check", ArtifactCreationProgressCheckScript)
  .register("agent-bridge-check", AgentBridgeCheckScript)
  .register("directory-home-bootstrap-check", DirectoryHomeBootstrapCheckScript)
  .register("directory-invite-capability-check", DirectoryInviteCapabilityCheckScript)
  .register("hub-sign-in-spaces-check", HubSignInSpacesCheckScript)
  .register("scoped-presence-check", ScopedPresenceCheckScript)
  .register("world3d-interaction-check", World3dInteractionCheckScript)
  .register("world3d-modelling-check", World3dModellingCheckScript)
  .register("surface-switch-check", SurfaceSwitchCheckScript)
  .register("input-ledger-check", InputLedgerCheckScript)
  .register("window-scope-check", WindowScopeCheckScript)
  .register("history-key-route-check", HistoryKeyRouteCheckScript)
  .register("tool-shortcuts-check", ToolShortcutsCheckScript)
  .register("surface-retention-check", SurfaceRetentionCheckScript)
  .register("document-opening-scope-check", DocumentOpeningScopeCheckScript)
  .register("view-state-carriage-check", ViewStateCarriageCheckScript);

if (isMainModuleV1(import.meta.url)) await receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));
