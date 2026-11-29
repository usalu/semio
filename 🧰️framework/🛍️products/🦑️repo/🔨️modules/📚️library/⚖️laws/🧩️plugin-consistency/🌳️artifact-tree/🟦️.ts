/** 🌳️ Plugin consistency law: artifact panels hold only the artifact tree, so their Rust sources build entity rows and never buttons, toggles or form controls.
 * @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🧭️breaches/🟦️.ts
 */
import { type BreachRecord } from "../../../🚨️policy/🔖️breach/🟦️.ts";
import { POLICY_SKIP_DIRS, policyReadFileSafe } from "../../../🔍️discovery/📖️source-access/🟦️.ts";
import { policyMaskLiterals, policyTestModSpans } from "../../../🔍️discovery/📋️policy/🔎️source/🟦️.ts";
import { readdirSync, type Dirent } from "node:fs";
import { join } from "node:path";

//#region 🔧️PolicyRuleArtifactPanelTree
const POLICY_ARTIFACT_PANEL_DIR = "🗿️artifact";
const POLICY_PANELS_SEGMENT = "📌️panels";
const POLICY_ARTIFACT_TAB_RE = /\bkind\s*:\s*PanelTabKind::App\(\s*(?:\w+::)*FRAMEWORK_PANEL_TAB_ARTIFACT_ID\b/;
const POLICY_ARTIFACT_PANEL_FORBIDDEN_RE = /(fn\s+)?(?<![\w.])(tree_item_with_action_draggable|tree_item_with_action|activation_target|button|toggle|input|select|slider|number_stepper|vector_input|color_input|icon_select)\s*\(/g;

/** 🔎️Repo-wide non-test `*.rs` paths (repo-relative) below a `📌️panels/<dir>/` folder. */
function policyDiscoverPanelSources(repoRoot: string): string[] {
  const found: string[] = [];
  const walk = (relDir: string, inPanels: boolean): void => {
    let entries: Dirent[];
    try {
      entries = readdirSync(join(repoRoot, relDir), { withFileTypes: true });
    } catch {
      return;
    }
    for (const ent of entries) {
      const childRel = relDir ? `${relDir}/${ent.name}` : ent.name;
      if (ent.isDirectory()) {
        if (POLICY_SKIP_DIRS.has(ent.name) || ent.name === "🧪️tests") continue;
        walk(childRel, inPanels || ent.name === POLICY_PANELS_SEGMENT);
        continue;
      }
      if (inPanels && ent.name.endsWith(".rs") && !childRel.endsWith(`/${POLICY_PANELS_SEGMENT}/${ent.name}`)) found.push(childRel);
    }
  };
  walk("", false);
  return found.sort();
}

function policyPanelDir(relPath: string): string {
  const parts = relPath.split("/");
  return parts.slice(0, parts.lastIndexOf(POLICY_PANELS_SEGMENT) + 2).join("/");
}

const policyCodeOnly = (raw: string): string => policyMaskLiterals(raw).replace(/\/\/.*$/, "");

/**
 * 🍃️Rule: a Rust source of the artifact panel (a `📌️panels/🗿️artifact/` folder, or any `📌️panels/<dir>/` folder whose non-test code declares a `PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID)` tab) must build entity rows only:
 * every `tree_item_with_action`/`tree_item_with_action_draggable`/`activation_target`/button/toggle/form-control builder call is a breach at its exact line. No allowlist.
 */
export function policyArtifactPanelTreeBreaches(repoRoot: string): BreachRecord[] {
  const sources = policyDiscoverPanelSources(repoRoot).map((path) => {
    const lines = policyReadFileSafe(repoRoot, path).split(/\r?\n/);
    const testSpans = policyTestModSpans(lines);
    const live = lines.map((raw, i) => ({ no: i + 1, code: testSpans.some((s) => s.startLine <= i + 1 && i + 1 <= s.endLine) ? "" : policyCodeOnly(raw) }));
    return { path, dir: policyPanelDir(path), live };
  });
  const artifactDirs = new Set(sources.filter((s) => s.dir.endsWith(`/${POLICY_ARTIFACT_PANEL_DIR}`) || s.live.some((l) => POLICY_ARTIFACT_TAB_RE.test(l.code))).map((s) => s.dir));
  const breaches: BreachRecord[] = [];
  for (const source of sources) {
    if (!artifactDirs.has(source.dir)) continue;
    for (const { no, code } of source.live) {
      for (const m of code.matchAll(POLICY_ARTIFACT_PANEL_FORBIDDEN_RE)) {
        if (m[1]) continue;
        breaches.push({
          id: `artifact-panel-tree-${source.path}-${no}-${m[2]}`,
          summary: `Artifact panel ${source.path}:${no} calls "${m[2]}(" but the artifact panel holds only the artifact tree`,
          kind: "app-plugin/artifact-panel-tree",
          scope: source.path,
          line: no,
          priority: "high",
          reason: "The artifact panel is the artifact tree: it lists entity rows (tree_item, tree_item_desc, tree_group, row targets) and never hosts actions, buttons, toggles or form controls; those belong to the inspection and catalogue panels.",
          solution: `Remove the "${m[2]}(" call at ${source.path}:${no}; build a plain tree_item row with a row target and move the control into the inspection or catalogue panel.`,
        });
      }
    }
  }
  return breaches;
}
//#endregion 🔧️PolicyRuleArtifactPanelTree
