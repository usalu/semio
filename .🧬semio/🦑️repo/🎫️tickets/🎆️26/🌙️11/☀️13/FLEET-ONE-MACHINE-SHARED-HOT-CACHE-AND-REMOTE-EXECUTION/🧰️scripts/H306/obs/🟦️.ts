import schema from "./🧬️schema/🔣️.json" with {type: "json"};

/** 👁️ The authored observed-something law: mode switch, default mode and the shrinking list of exempt test files. See https://bun.sh/docs/test/writing#expect-hasassertions */
export const testObservedLawV1 = schema.definitions.Law.const;
/** 🎚️ The mode in force: the variable when it names a known mode, else the authored default. */
export type TestObservedModeV1 = "enforce" | "off";
/** 🧱️ What the law needs of a test runner: a hook before every test and `expect.hasAssertions`. */
export type TestObservedHostV1 = Readonly<{beforeEach: (hook: () => void) => void; expect: {hasAssertions: () => void}; file: () => string}>;
/** 🏷️ One exempt test file and why. */
export type TestObservedExemptionV1 = Readonly<{path: string; reason: string}>;

const portable = (path: string): string => path.replaceAll("\\", "/");

/** 🎚️ The mode of an environment: `off` only when the variable says so, so a typo never silences the law. */
export function testObservedModeV1(environment: Readonly<Record<string, string | undefined>> = process.env): TestObservedModeV1 {
  return environment[testObservedLawV1.modeVariable] === "off" ? "off" : "enforce";
}

/** 🏷️ Whether `file` is listed as exempt: exact match of a listed repository-relative path against the end of the absolute path. */
export function testObservedExemptV1(file: string, exempt: readonly TestObservedExemptionV1[] = testObservedLawV1.exempt): boolean {
  const target = portable(file);
  return exempt.some((row) => target === portable(row.path) || target.endsWith(`/${portable(row.path)}`));
}

/** 🛡️ Installs the law in a test process: `expect.hasAssertions()` before every test unless the mode is `off` or the running test file is exempt. Answers whether the law is armed. */
export function installTestObservedLawV1(host: TestObservedHostV1, environment: Readonly<Record<string, string | undefined>> = process.env, exempt: readonly TestObservedExemptionV1[] = testObservedLawV1.exempt): boolean {
  if (testObservedModeV1(environment) === "off") return false;
  host.beforeEach(() => { if (!testObservedExemptV1(host.file(), exempt)) host.expect.hasAssertions(); });
  return true;
}

type Callable = ((...input: unknown[]) => unknown) & Record<string, unknown>;

/** 🔢️ Wraps `node:assert` (callable and every method) so that each assertion that ran also counts as one observation for the runner; `AssertionError`, `strict` and the other non-function members stay as they are. See https://nodejs.org/api/assert.html */
export function observeNodeAssertV1(target: Callable, count: () => void): Callable {
  const wrapped = ((...input: unknown[]) => { const answer = target(...input); count(); return answer; }) as Callable;
  for (const key of Object.keys(target)) {
    const member = target[key];
    wrapped[key] = typeof member === "function" && key !== "AssertionError" && key !== "CallTracker" ? (...input: unknown[]) => { const answer = (member as Callable)(...input); count(); return answer; } : member;
  }
  wrapped.strict = wrapped;
  return wrapped;
}
