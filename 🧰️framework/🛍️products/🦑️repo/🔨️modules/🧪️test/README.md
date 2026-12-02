# 🧪️ Repository test platform

Protocol **v2**. The unit of coverage is `artifact × standard × smallest owning subset × runtime
mutation × expected outcome class × fixture × subject implementation × platform` — never sharded or
reported at artifact level. Full specification, worked BRep example and current gaps:
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️27/SUBSET-SCOPED-EXTERNAL-ORACLE-MUTATION-TESTING/📓️protocol-v2-specification.md`.

A test is owned by the **nearest language-neutral domain owner** — the taxonomy entity that defines
the behaviour — never by a Rust crate, a TypeScript package, a Go module or a .NET project. Its
behaviour is specified once in a language-neutral feature file and exercised through one native
adapter per implementation.

```
<owner>/
├── 🖼️assets/                       static production data
├── 📚️examples/<example>/           executable usage projects, with their own 🧪️tests
├── 🔮️oracles/<oracle>/             real reference implementations, with their own 🧪️tests
├── 🧪️tests/
│   ├── 🧫️fixtures/                 immutable examples shared by this owner's tests
│   └── <emoji><kebab-case>/         one case for a language-neutral capability
│       ├── 🧫️fixtures/             immutable examples private to this case
│       ├── 🥒️.feature             the normative, language-neutral contract
│       ├── 🦀️.rs                  one adapter per claimed implementation
│       ├── 🟦️.ts
│       ├── 🐹️.go
│       ├── 🐍️.py
│       └── 🔷️.cs
└── 📦️packages/<language>/          the implementations under test
```

These four collection names are exact: `🧪️tests`, `🧫️fixtures`, `📚️examples`, and `🔮️oracles`.
Test helpers and harness code belong inside the test-case implementation that uses them. A fixture
may contain any modeled path as inert input; executable examples and oracles remain subject to the
same testing layout as other semantic owners.

## Commands

```bash
repo run @semio-tech/repo-test-domain:test-discover                 # every case the build graph will generate a project for
repo run @semio-tech/repo-test-domain:test-doctor                   # toolchains; a missing one fails setup, never skips
repo run @semio-tech/repo-test-domain:test-contract                 # everything provable without executing a test
repo run @semio-tech/repo-test-domain:test-oracle -- <level>         # the reference implementation only
repo run @semio-tech/repo-test-domain:test-subject -- <level>         # this repository's implementations only
repo run @semio-tech/repo-test-domain:test-parity -- <level>         # oracle + subjects + semantic comparison
repo run @semio-tech/repo-test-domain:test -- <level>         # contract, then parity
repo run @semio-tech/repo-test-domain:test-report                   # re-render JUnit from the last run
repo run @semio-tech/repo-test-domain:test-clean -- [--dry] [--stale]  # marked generated test state, nothing else
repo run @semio-tech/repo-test-domain:test-dependency               # oracle purity + production reachability
repo run @semio-tech/repo-test-domain:test-inventory                # runs the owner's production bridge; runtime = manifest = tests
repo run @semio-tech/repo-test-domain:test-fixture-generate
repo run @semio-tech/repo-test-domain:test-fixture-reproduce
repo run @semio-tech/repo-test-domain:test-fixture-verify
repo run @semio-tech/repo-test-domain:test-fixture-audit
repo run @semio-tech/repo-test-domain:test-probe -- [--json]        # lists external measurement tools and their qualification status
repo run @semio-tech/repo-test-domain:test-matrix -- [--enforce]     # the 16-dimension coverage report; --enforce applies the 6 release gates
repo run @semio-tech/repo-test-domain:test-gc -- [--apply]       # mark-and-sweep over the fixture CAS and run directories; dry by default
```

`--owner <path>`, `--owner-root <path>`, `--case <slug>` and `--project <name>` narrow case-based phases;
`--implementation <id>` narrows their subject implementations. In `run`, `oracle`, `subject`, and `parity`, `--scenario <expanded-id>` selects exactly one scenario within exactly one selected case; unknown IDs and scenarios above the requested level are errors. `discover` lists all cases.
Choose **New Task** (`Ctrl+B n`), search `repo test` plus the phase and select its registered target. Extra selectors go in **Arguments**, results appear in the task output and the task menu controls cancellation. Every
test owner has one generated project (`repo run <project>:lint|test`): `lint` runs its contract phase and `test` runs its cases
(`cases <owner> [level] [--facet <phase>] [--case <slug>]`), the level and selection passed as arguments.

Protocol v2 defines the full selector vocabulary — `--artifact`, `--standard`, `--subset`,
`--mutation`, `--outcome`, `--case`, `--fixture-class`, `--fixture-family`, `--oracle`, `--probe`,
`--implementation`, `--platform`, `--agent`, `--run`, `--status`.
Current `inventory`, `fixture`, `probe` and `matrix` commands consume relevant selectors;
ordinary `contract`, `oracle`, `subject`, `parity` and `run` use the case/subject selectors above.
The full coordinate is a reporting requirement, not a claim that every phase currently filters every
selector.

## Adding a feature — the lifecycle

1. **Declare the owner and capability.** Find the smallest language-neutral owner that defines the
   behaviour.
2. **Create the case.** `🧪️tests/<emoji><kebab-case>/🥒️.feature`. The directory carries one leading
   emoji grapheme followed by a kebab-case slug — `testCaseSlugPattern` in `🔣️taxonomy.json` — so a
   case obeys the same path-emoji statute as every other directory while the derived project name
   (which drops the emoji) stays typable.
3. **Research a reference implementation.** Search `📇️registry/🔣️.json` first, then the
   existing test dependencies. Only when no approved library can support the behaviour do you compare
   new candidates — on feature coverage, standard conformance, determinism, platform support,
   malformed-input behaviour, maintenance, license, transitive cost, offline operation, and whether
   every external type can be hidden behind the owned test protocol. The detailed comparison belongs
   in the ticket; the durable outcome is the registry entry and the lockfile.
4. **Write the scenarios.** Feature tags `@capability-…`, `@oracle-…` (or `@no-oracle-…`) and
   `@comparison-…`; per scenario `@id-…`, exactly one `@level-…` and exactly one `@mode-…`.
5. **Make `contract` green** before writing any code.
6. **Make `oracle` green.** This proves the library really supports the case, that the fixtures are
   valid, and that the expected result was not invented by hand.
7. **Implement the subject in one language** and make `subject` green.
8. **Implement every other claimed language** against the same feature and fixtures.
9. **Run `parity`.** Every subject must match the oracle, and the subjects must match each other.
10. **Run `dependency`.** Every external dependency of the feature must be test-only and absent from
    the public API and from production artifacts.
11. **Run `clean --dry`.** All output must be cache-local; no fixture may change.
12. **Delete the replaced legacy test** in the same owner change. Never leave two test hierarchies alive.

## Mutations, subsets and external oracles

A runtime mutation is owned by the **smallest semantic subset**, never by an artifact-wide or `*`/`any`
wildcard scope — a cross-subset operation declares an explicit typed `compound` instead of falling
back to the whole artifact. The owner's `🔮️oracles/🔣️.json` carries a `MutationManifest` naming, per
mutation, the production dispatch variant it corresponds to and the outcome classes
(`applied|no-op|empty|disjoint|rejected`) it can reach. `repo run @semio-tech/repo-test-domain:test-inventory` runs the owner's
**production mutation bridge** (`🏭️bridge/📜️script.ts`, discovered by walking up from the owner) and
`repo run @semio-tech/repo-test-domain:test-contract` then requires runtime dispatch, the manifest and the claimed test catalog
to agree **exactly** — a mutation reachable in production and missing from the manifest, or declared in
the manifest with no dispatch behind it, is a blocking breach, not a coverage footnote.

Every mutation additionally requires a **qualifying** third-party oracle
(`third-party-library | third-party-cli | standards-reference-tool`) for at least one declared
capability, counted independently per **engine family** where a requirement raises
`distinctEngineFamilies` above 1. A second implementation written inside this repository from this
repository's own schemas is registered as `cross-semio-implementation` and is a required supplement,
never a substitute — both halves read the same specification, so a misreading of it produces two
agreeing wrong answers. A `noOracleDecision` can never cover a mutation capability.

Protocol v2 requires a case that compares more than one produced artifact, or needs a measured metric
rather than a structural JSON diff, to declare a `ComparisonPipeline` instead of a single
`ComparisonProfileSpec`: an ordered list of stages, each specifying one registered **probe** — an
external process or library that computes; the orchestrator is required to evaluate the typed JSON it
emits against declarative `<key>Max`/`<key>Min`/`<key>Equal`/bare-equality assertions, never computing a
metric itself. An unqualified probe stage declares `optional: true` and must still be run and reported,
but no release gate may claim its guarantee. Full detail, the assertion-lookup rules, the tolerance
formula, the coverage dimensions and a migration checklist for moving an owner onto this contract:
`.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️27/SUBSET-SCOPED-EXTERNAL-ORACLE-MUTATION-TESTING/📓️protocol-v2-specification.md`.

The current generic `run`/`parity` route still uses projection profiles. Typed pipeline evaluation is
available as a library capability; generic stage execution and report collection are not yet wired
into that route.

## Reaching a reference library — in any language

An oracle runs in whichever implementation its registry `ecosystem` names, and the registry is the
single source of truth for the library it needs: declaring the oracle IS the declaration. A `python`
oracle provisions its `package` and every nested `packages` row into the Python host, a `javascript`
oracle resolves them from the repository's `node_modules` for the TypeScript host. `version` pins
the release (a bare release is exact; a leading comparator such as `>=2.5.0` is a range; `locked`,
`*` and `builtin` leave it unpinned) and `module` names the import when it differs from the
distribution name. Nothing is repeated in a second field.

The owner's `🔮️oracles/🔣️.json` carries `oracleHostPackages` only for what no oracle describes: LOCAL
in-repo source, always with a `path`. An external library is never declared there; register it as an
oracle in the subset that uses it.

```json
"oracleHostPackages": [
  { "implementation": "rust",   "package": "semio-s-plugin-stdio-test-oracle", "path": "…/📦️packages/🦀️rust", "features": ["oracles"] }
]
```

`path` decides how the entry is provisioned, and it is the only thing that does:

* **With a path** the entry is LOCAL in-repo source. The Rust host writes a `Cargo.toml` that
  depends on it by path — a crates.io coordinate is refused, because it would be an unreviewed
  dependency of a generated host.
* **Without a path** the entry (declared here or derived from an oracle) is an EXTERNAL distribution. The Python host builds a cache-local
  virtual environment under `.🧬semio/🦑️repo/⚡️cache/tests/hosts/`, keyed by the base interpreter
  and the declared package set so it is created once and reused by every run. Its site directory
  carries `semio-base-interpreter.pth`, which adds the base interpreter's own site directories (the
  locked workspace environment) behind the environment's, so a distribution the base already provides at the
  declared version is reused rather than downloaded — `--system-site-packages` would expose the
  environment's base installation instead and hide every package of the environment — and anything else, including
  a base copy that does not import at the declared version, is installed INTO the environment with
  `--ignore-installed`, where it shadows the base. The system interpreter is never written to. The TypeScript host resolves the package from the repository's own `node_modules`
  instead of installing a private copy — one lockfile, one version of every library — and reports
  the declaration as unmet if it does not resolve.

An external host package is derived from a registered oracle, so it is classified in
`🔒️dependencies.json` as `test-oracle` and held to the purity rule of that oracle's package:
it must not be production-reachable, and the production scan looks
for each ecosystem's own import syntax (`import x` / `from x import` for Python, `use x` for Rust,
`from "x"` / `require("x")` for JavaScript) in that ecosystem's own files.

### Workspace-permitted crates

One exemption, and only one: a Rust crate pinned in the ROOT `Cargo.toml` `[workspace.dependencies]`
table as an external distribution — today `serde`, `serde_json`, `wasm-bindgen`, `tokio` — is a
production dependency the workspace has already decided on. Registering a reader built on such a
crate as an oracle does not make production reach a reference; the reach predates the registration
and is governed by the workspace table. `dependency` prints every such package as
`workspace-permitted`, and `oracle-in-production`, `oracle-production-reachable` and
`probe-production-reachable` do not fire for it. The exemption is DERIVED from the root manifest, not
declared per registry entry, so removing a crate from `[workspace.dependencies]` re-arms the purity
rule for it in the same commit. Every other ecosystem, and every Rust crate outside that table, is
held to the unchanged rule.

## Rules and current enforcement

* `compose/**` is excluded in the discovery library, not by a CI path filter. No other area is
  permanently exempt — not legacy, not mixed, not currently broken.
* A missing tool fails setup. A timeout fails the case. There is no quarantine list, no known-broken
  allowlist and no mechanism anywhere that turns a failure into a skip.
* Fixtures are immutable. A scenario that needs to mutate one copies it into the case work directory
  first. `shared://` resolves under the semantic owner’s `🧪️tests/🧫️fixtures`; `asset://` resolves
  under its `🖼️assets`. Test-case directories contain their feature, implementations, and optional private `🧫️fixtures`.
  Fixtures are plain test inputs without their own schema. Production code must never depend on them.
* Comparison belongs to an owned profile, never to an adapter.
* Generated hosts and outputs live only under `.🧬semio/🦑️repo/⚡️cache/tests/`, carry an ownership
  marker, and are safe to delete. A committed generated wrapper is a taxonomy breach.
* The legacy backlog is shrink-only. `contract` fails when an area's unmanaged-test count grows.
* A wildcard subset id (`*`, `any`, `all`, `unconstrained`, empty) is refused wherever a mutation or a
  fixture names its subset — there is no representable "everything" scope.
* An empty coverage denominator does not read as 100%. `matrix --enforce` fails a release-gated
  dimension explicitly when nothing was measured for it, rather than passing on the absence of data.
* `gc` is dry by default everywhere it is offered; `--apply` is required to remove anything, and an
  `active` lease held by another agent, or a protected retention class, is never reclaimed regardless
  of age or size flags.
* Protocol v2 requires atomic publication of a complete run directory. The current public run path
  still writes result/report files in place and adds a completion marker. A separate atomic-run helper
  is not wired into that path; its remove-then-rename sequence does not yet provide uninterrupted
  previous-or-new visibility.
