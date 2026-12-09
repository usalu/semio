import { isAbsolute, relative, resolve } from "node:path";
import { findWorkspaceRoot } from "./🏠️workspace/🟦️.ts";
export { findWorkspaceRoot, type WorkspaceRootSearch } from "./🏠️workspace/🟦️.ts";
import { advanceScriptInvocation, checkScriptInvocation, type ScriptInvocation } from "./📥️invocation/🟦️.ts";
export { readScriptPolicy, checkScriptInvocation, scriptInvocationBudget, type ScriptPolicy, type ScriptControl, type ScriptInvocation, type ScriptProgress } from "./📥️invocation/🟦️.ts";
export {createIssuedResourceControlV1} from "./📥️invocation/🏃️process/🟦️.ts";

const implementationRoots = new WeakMap<object, string>();

/** 🏠️ The workspace root of the issued caller for a script whose own code lives in `implementationRoot`: the repository root the caller names when the environment of the issuer (`SEMIO_WORKSPACE_ROOT`) names the same checkout (the caller's root or its original), else the implementation root itself. Where the code is loaded from (a pinned lane, a snapshot) never decides where a script reads and writes the workspace. The same identity law as `sameCheckoutRootsV1` of the repository library, which this neutral layer cannot import. */
export function invocationWorkspaceRootV1(capabilities: object, implementationRoot: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  const held = capabilities as { workspaceRoot?: unknown; repositoryRoot?: unknown; originalRoot?: unknown };
  const root = typeof held.workspaceRoot === "string" ? held.workspaceRoot : typeof held.repositoryRoot === "string" ? held.repositoryRoot : undefined;
  if (root === undefined || !isAbsolute(root) || resolve(root) !== root) return implementationRoot;
  if (root === implementationRoot) return root;
  const original = typeof held.originalRoot === "string" && isAbsolute(held.originalRoot) ? resolve(held.originalRoot) : root, declared = environment.SEMIO_WORKSPACE_ROOT?.trim();
  return declared && [root, original].includes(resolve(declared)) ? root : implementationRoot;
}

/** 🧪️ The checkout a Cargo owner preparation runs, observes and writes in: the one its issuer names (`SEMIO_WORKSPACE_ROOT`), which must be the caller's root or its original checkout, whichever lane or snapshot the code was loaded from; the original checkout when nothing is named. A foreign path is refused, so the root a recipe reads is always the root its custody observer admits. */
export function preparationWorkspaceRootV1(capabilities: object, repoRoot: string, environment: Readonly<Record<string, string | undefined>> = process.env): string {
  const original = (capabilities as { originalRoot?: unknown }).originalRoot, held = typeof original === "string" && isAbsolute(original) ? resolve(original) : repoRoot, declared = environment.SEMIO_WORKSPACE_ROOT?.trim();
  if (!declared) return held;
  if (![resolve(repoRoot), held].includes(resolve(declared))) throw new Error("Actual Cargo preparation workspace required");
  return resolve(declared);
}

/** 🏛️ Where a path of the code of a script lies inside the original checkout of its caller (the checkout a Cargo owner preparation runs, observes and writes in, whatever lane or snapshot the code was loaded from): the path below the implementation root, taken below the original root. */
export function originalCheckoutPathV1(originalRoot: string, implementationRoot: string, path: string): string {
  return resolve(originalRoot, relative(resolve(implementationRoot), resolve(path)));
}

/** 🧭️Bundle command; `run` receives argv segments after the subcommand (e.g. `dev mcp` → `["mcp"]`). */
export abstract class Script<Capabilities extends object = object> {
  protected readonly root: string;
  protected readonly repoRoot: string;
  protected readonly invocation: ScriptInvocation<Capabilities>;

  /** 🧬️ The checkout this script's own code was loaded from (a pinned lane or snapshot): the only root for reading the implementation's sources; `repoRoot` is the caller's workspace. */
  protected get implementationRoot(): string { return implementationRoots.get(this) ?? this.repoRoot; }

  /** 🏛️ The original checkout of the caller's workspace, where stores, receipts and publications live: the issued `originalRoot` of a caller born in a command snapshot, else `repoRoot`. */
  protected get originalRoot(): string {
    const original = (this.invocation.capabilities as { originalRoot?: unknown }).originalRoot;
    return typeof original === "string" && isAbsolute(original) && invocationWorkspaceRootV1(this.invocation.capabilities, this.repoRoot) === this.repoRoot ? resolve(original) : this.repoRoot;
  }

  /** 🧱️ The root a Cargo owner preparation recipe reads and writes: the root its planner runs it in (`SEMIO_WORKSPACE_ROOT` while `SEMIO_CARGO_PREPARATION_ACTIVE` names the recipe: the live checkout, the original of a snapshot lane or the overlay of a captured cut), never the live original a cut was taken from, so the output follows the bytes the preparation holds and not the edits of peers; outside a preparation it is the original checkout. */
  protected get preparationRoot(): string {
    const named = process.env.SEMIO_CARGO_PREPARATION_ACTIVE ? process.env.SEMIO_WORKSPACE_ROOT?.trim() : undefined;
    return named && isAbsolute(named) ? resolve(named) : this.originalRoot;
  }

  /** 🧪️ A path of this script's own code (its `root` by default) inside its preparation checkout. */
  protected preparationCheckoutPath(path: string = this.root): string { return originalCheckoutPathV1(this.preparationRoot, this.implementationRoot, path); }

  /** 🏛️ A path of this script's own code (its `root` by default) inside the original checkout of the caller, where a Cargo owner preparation runs, observes and writes. */
  protected originalCheckoutPath(path: string = this.root): string { return originalCheckoutPathV1(this.originalRoot, this.implementationRoot, path); }

  constructor(root: string, repoRoot: string, invocation: ScriptInvocation<Capabilities>) {
    checkScriptInvocation(invocation);
    this.invocation = invocation;
    this.root = root;
    this.repoRoot = repoRoot;
  }
  abstract run(segments: string[]): void | Promise<void>;
}

/** 📦️Bundle-scoped command with `root` at the package directory. */
export abstract class BundleScript<Capabilities extends object = object> extends Script<Capabilities> {
  constructor(bundleRoot: string, repoRoot: string, invocation: ScriptInvocation<Capabilities>) {
    super(bundleRoot, repoRoot, invocation);
  }
}
export type ScriptCommand<Capabilities extends object = object> = new (root: string, repoRoot: string, invocation: ScriptInvocation<Capabilities>) => Script<Capabilities>;
export type ScriptCommandLoader<Capabilities extends object = object> = (invocation: ScriptInvocation<Capabilities>, segments: readonly string[]) => Promise<ScriptCommand<Capabilities>>;

/** 📜️Declarative subcommand registry for a single `script.ts`. */
export class ScriptRouter<Capabilities extends object = object> {
  private readonly commands = new Map<string, (invocation: ScriptInvocation<Capabilities>, segments: readonly string[]) => ScriptCommand<Capabilities> | Promise<ScriptCommand<Capabilities>>>();
  readonly bundleRoot: string;
  readonly repoRoot: string;

  constructor(bundleRoot: string, repoRoot: string = findWorkspaceRoot(bundleRoot)) {
    this.bundleRoot = bundleRoot;
    this.repoRoot = repoRoot;
  }

  /** 📌️Registers a subcommand implemented by a `Script` subclass. */
  register(name: string, Command: ScriptCommand<Capabilities>): this {
    this.add(name, () => Command);
    return this;
  }

  /** 🔤️Whether a subcommand name is registered. */
  has(name: string): boolean {
    return this.commands.has(name);
  }

  /** 🧲️Takes over every subcommand of another router, refusing duplicate names. */
  adopt(other: ScriptRouter<Capabilities>): this {
    for (const [name, load] of other.commands) this.add(name, load);
    return this;
  }

  /** 💤️Loads only the selected command owner, sharing one load across concurrent dispatches. */
  registerLazy(name: string, load: ScriptCommandLoader<Capabilities>): this {
    let command: Promise<ScriptCommand<Capabilities>> | undefined;
    this.add(name, (invocation, segments) => command ??= Promise.resolve().then(() => load(invocation, segments)));
    return this;
  }

  /** 🚦️Runs `gate` on every dispatch with the segments after the command name, then loads the command owner once; a failed load is retried by the next dispatch. */
  registerGated(name: string, gate: (invocation: ScriptInvocation<Capabilities>, segments: readonly string[]) => Promise<void>, load: () => Promise<ScriptCommand<Capabilities>>): this {
    let command: Promise<ScriptCommand<Capabilities>> | undefined;
    this.add(name, async (invocation, segments) => {
      await gate(invocation, segments);
      return command ??= load().catch((error: unknown) => { command = undefined; throw error; });
    });
    return this;
  }

  private add(name: string, load: (invocation: ScriptInvocation<Capabilities>, segments: readonly string[]) => ScriptCommand<Capabilities> | Promise<ScriptCommand<Capabilities>>): void {
    if (!name || name.trim() !== name) throw Error("Command name must be nonempty and trimmed");
    if (this.commands.has(name)) throw Error(`Command ${JSON.stringify(name)} is already registered`);
    this.commands.set(name, load);
  }

  /** 📋️Human-readable usage line for this router. */
  usage(): string {
    const names = [...this.commands.keys()];
    if (names.length === 0) return "repo ./📜️script.ts policy";
    return `repo ./📜️script.ts <${names.join("|")}> [args…]`;
  }

  /** 📊️Whether any subcommands are registered (policy-only bundles may have none). */
  hasCommands(): boolean {
    return this.commands.size > 0;
  }

  /** ▶️Dispatches `segments[0]` to a registered command class. */
  async run(segments: string[], invocation: ScriptInvocation<Capabilities>): Promise<void> {
    checkScriptInvocation(invocation);
    const name = segments[0];
    if (!name) throw Error(`usage: ${this.usage()}`);
    const load = this.commands.get(name);
    if (!load) throw Error(`unknown command ${JSON.stringify(name)}; usage: ${this.usage()}`);
    await advanceScriptInvocation(invocation, name, "loading");
    const Command = await load(invocation, segments.slice(1));
    await advanceScriptInvocation(invocation, name, "running");
    const command = new Command(this.bundleRoot, invocationWorkspaceRootV1(invocation.capabilities, this.repoRoot), invocation);
    implementationRoots.set(command, this.repoRoot);
    await Promise.resolve(command.run(segments.slice(1)));
    await advanceScriptInvocation(invocation, name, "complete");
  }
}
