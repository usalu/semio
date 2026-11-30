/** 🧷️ Plugin consistency law: `.action_args`/`.command_args` must name an id the same app declares as an action respectively a command; the builder silently drops args of an undeclared id.
 * @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🧭️breaches/🟦️.ts
 */
import { type BreachRecord } from "../../../🚨️policy/🔖️breach/🟦️.ts";
import { POLICY_SKIP_DIRS, policyReadFileSafe } from "../../../🔍️discovery/📖️source-access/🟦️.ts";
import { policyMaskLiterals } from "../../../🔍️discovery/📋️policy/🔎️source/🟦️.ts";
import { policyLineOfIndex } from "../../../🔍️discovery/📍️source-coordinate/🟦️.ts";
import { readdirSync, type Dirent } from "node:fs";
import { join } from "node:path";

//#region 🔧️PolicyRuleArgSetters
const POLICY_ARG = String.raw`("(?:[^"\\]|\\.)*"|[A-Za-z_][\w:]*)`;
const POLICY_SETTER_RE = new RegExp(String.raw`\.(action_args|command_args)\(\s*${POLICY_ARG}\s*,\s*(?=vec!|Vec::)`, "g");
const POLICY_ACTION_DECLARATION_RES = [
  new RegExp(String.raw`\.(?:mutation|view_action|shell_action)\(\s*${POLICY_ARG}\s*,`, "g"),
  new RegExp(String.raw`ActionDefinition::\w+\(\s*${POLICY_ARG}\s*,`, "g"),
  new RegExp(String.raw`ActionDefinition\s*\{[^{}]*?\bid:\s*${POLICY_ARG}`, "g"),
];
const POLICY_COMMAND_DECLARATION_RES = [
  new RegExp(String.raw`\.(?:app_command|mutation_command|view_command|shell_command)\(\s*${POLICY_ARG}\s*,`, "g"),
  new RegExp(String.raw`CommandDefinition::\w+\(\s*${POLICY_ARG}\s*,`, "g"),
  new RegExp(String.raw`CommandDefinition\s*\{[^{}]*?\bid:\s*${POLICY_ARG}`, "g"),
];
const POLICY_OPAQUE_DECLARATION_RE = /\.(?:command|action_with)\(\s*(?!(?:[\w:]*::)?(?:Command|Action)Definition\b)\S/g;
const POLICY_CONST_RE = /\bconst\s+(\w+)\s*:\s*&(?:'static\s+)?str\s*=\s*"((?:[^"\\]|\\.)*)"/g;

/** 🔎️Non-test `*.rs` paths (repo-relative), skipping the shared skip dirs and `🧪️tests` folders. */
function policyDiscoverRustSources(repoRoot: string): string[] {
  const found: string[] = [];
  const walk = (relDir: string): void => {
    let entries: Dirent[];
    try {
      entries = readdirSync(join(repoRoot, relDir), { withFileTypes: true });
    } catch {
      return;
    }
    for (const ent of entries) {
      const childRel = relDir ? `${relDir}/${ent.name}` : ent.name;
      if (ent.isDirectory()) {
        if (!POLICY_SKIP_DIRS.has(ent.name) && ent.name !== "🧪️tests") walk(childRel);
      } else if (ent.name.endsWith(".rs")) found.push(childRel);
    }
  };
  walk("");
  return found.sort();
}

/** 📦️The app scope of a source: its `✏️editor` folder, else the file itself. */
function policyAppScope(path: string): string {
  const parts = path.split("/");
  const at = parts.lastIndexOf("✏️editor");
  return at < 0 ? path : parts.slice(0, at + 1).join("/");
}

/** 🧹️The source with `//` comments blanked (offsets and literals kept). */
function policyBlankComments(text: string): string {
  return text.split("\n").map((line) => {
    const cut = policyMaskLiterals(line).indexOf("//");
    return cut < 0 ? line : line.slice(0, cut) + " ".repeat(line.length - cut);
  }).join("\n");
}

const policyLiteral = (arg: string): string | undefined => (arg.startsWith('"') ? arg.slice(1, -1) : undefined);

export type PolicyArgSetterScan = { breaches: BreachRecord[]; skipped: number };

/**
 * 🧷️Rule: within one app scope, every `.action_args("id", …)` names an id declared as an action and every `.command_args("id", …)` one declared as a command
 * (`.mutation`/`.view_action`/`.shell_action`/`ActionDefinition`, `.app_command`/`.mutation_command`/`.view_command`/`.shell_command`/`CommandDefinition`).
 * Only setters whose args are a `vec!`/`Vec::` are app builder setters; context-menu `Menu::action_args(id, DslValue…)` calls are ignored. Constants resolve within the scope, else by a repo-wide unique name; an unresolvable setter id is skipped and counted, and a scope with an unresolvable declaration (a constant, or a `.command(helper())` call) reports only wrong-kind breaches.
 */
export function policyArgSetterScan(repoRoot: string): PolicyArgSetterScan {
  const scopes = new Map<string, { path: string; code: string }[]>();
  for (const path of policyDiscoverRustSources(repoRoot)) {
    const scope = policyAppScope(path);
    const sources = scopes.get(scope) ?? [];
    sources.push({ path, code: policyBlankComments(policyReadFileSafe(repoRoot, path)) });
    scopes.set(scope, sources);
  }
  const shared = new Map<string, string | null>();
  for (const sources of scopes.values()) for (const { code } of sources) for (const m of code.matchAll(POLICY_CONST_RE)) shared.set(m[1]!, shared.has(m[1]!) && shared.get(m[1]!) !== m[2] ? null : m[2]!);
  const breaches: BreachRecord[] = [];
  let skipped = 0;
  for (const sources of scopes.values()) {
    if (!sources.some((source) => source.code.includes("_args("))) continue;
    const constants = new Map<string, string | null>();
    for (const { code } of sources) for (const m of code.matchAll(POLICY_CONST_RE)) constants.set(m[1]!, constants.has(m[1]!) && constants.get(m[1]!) !== m[2] ? null : m[2]!);
    const resolve = (arg: string): string | undefined => policyLiteral(arg) ?? constants.get(arg.split("::").pop()!) ?? shared.get(arg.split("::").pop()!) ?? undefined;
    const actions = new Set<string>();
    const commands = new Set<string>();
    let open = false;
    for (const { code } of sources) {
      if (new RegExp(POLICY_OPAQUE_DECLARATION_RE).test(code)) open = true;
      for (const [res, into] of [...POLICY_ACTION_DECLARATION_RES.map((re) => [re, actions] as const), ...POLICY_COMMAND_DECLARATION_RES.map((re) => [re, commands] as const)]) {
        for (const m of code.matchAll(res)) {
          const id = resolve(m[1]!);
          if (id === undefined) open = true;
          else into.add(id);
        }
      }
    }
    for (const { path, code } of sources) {
      for (const m of code.matchAll(POLICY_SETTER_RE)) {
        const setter = m[1]!;
        const id = resolve(m[2]!);
        if (id === undefined) {
          skipped += 1;
          continue;
        }
        const [own, other, ownKind, otherKind] = setter === "action_args" ? [actions, commands, "action", "command"] : [commands, actions, "command", "action"];
        if (own.has(id)) continue;
        const line = policyLineOfIndex(code, m.index!);
        const wrongKind = other.has(id);
        if (!wrongKind && open) {
          skipped += 1;
          continue;
        }
        breaches.push({
          id: `arg-setter-${path}-${line}-${id}`,
          summary: wrongKind ? `${path}:${line} sets args of "${id}" with .${setter} but it is declared as a ${otherKind}` : `${path}:${line} sets args of "${id}" with .${setter} but the app declares no such ${ownKind}`,
          kind: "app-plugin/arg-setter-declaration",
          scope: path,
          line,
          priority: "high",
          reason: "The app builder silently drops args of an id it does not declare as that kind, so the declared args never reach the manifest.",
          solution: wrongKind ? `Use the ${otherKind} setter for "${id}" at ${path}:${line}.` : `Declare "${id}" as a ${ownKind} in the same app, or remove the setter at ${path}:${line}.`,
        });
      }
    }
  }
  return { breaches, skipped };
}

/** 🧷️The breaches of [`policyArgSetterScan`]. */
export function policyArgSetterBreaches(repoRoot: string): BreachRecord[] {
  return policyArgSetterScan(repoRoot).breaches;
}
//#endregion 🔧️PolicyRuleArgSetters
