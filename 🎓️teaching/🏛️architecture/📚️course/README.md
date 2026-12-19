# 📚️ Architektur und Technologie

The course website of **architektur-und-technologie.de** and its proctor at **semio.iek.uni-hannover.de**: the
architecture course (`🔣️.json`, id `architecture`) with the quizzes it names, rendered by `@semio-tech/course-react` in a
static site on a CDN and proctored by `proctor` (`🎓️teaching/🛂️proctor`), an API-only server over one SQLite file that
runs as a zero-touch Docker stack. Both hosts, the image and the port live in one place, `🚀️deploy/🔣️.json`; the Vite
config, the operator verbs and the tests read them there.

The overview starts with profile, quizzes, leaderboard, badges, and preferences cards. A shared introductory walkthrough overlays the overview on the first visit; the profile card opens explicit sign-in. The site speaks German (`site.language` of `🚀️deploy/🔣️.json`) until its learner chooses English with the language switch, whatever the browser asks for; the choice is kept on the device. Quizzes opens
the topic grid: Energie, Parametrik, Grasshopper, Excel, Building Information Modelling, Optimierung, and Künstliche Intelligenz. Energie
opens the existing physics, ventilation, heating, cooling, and demand quiz cards. Each other topic contains its authored subject quiz with terminology, classification and application exercises; the topic Künstliche Intelligenz is a placeholder without quizzes that offers its finger exercise Large Language Models.
The configured release schedule controls access to these quizzes. Every grid keeps the same glass backdrop, pointer pan, crisp hover or keyboard focus, and opening zoom.
Escape and Up return one level; Overview returns to the root. Topic and quiz IDs also name direct hash links.

| Path | What |
|---|---|
| `🔣️.json` | the course: introduction, topics owning quiz IDs, quiz paths (relative to this file), badges |
| `🟦️.ts`, `🌐️.html` | the site entry: `mountCourse(root, { proctor: <baked proctor origin or "">, tenant: "architecture", material, logo, legal: site.legal, pets: () => import("../🐾️pets/🟦️.ts")… })` — `logo` the emblem, `language` the site's own language and `legal` the imprint and privacy links of `🚀️deploy/🔣️.json`, `pets` the menagerie loaded lazily (see [Pets](#pets)) |
| `📚️course/🟦️.ts` | the material the site hands the course app, as a lazy source: the course and the quizzes it names, imported on demand in course order — one chunk each, all fetched while the page already shows and hinted at low priority by the release document —, so the first paint weighs none of the solutions and the page goes on working [while the proctor is away](#while-the-proctor-is-away) from the moment they have arrived |
| `🎨️.css` | the brand layer: the semio palette compiled to custom properties, its fonts shipped with the build |
| `🏗️builder/🌐️vite/🟦️.ts` | Vite configuration: host HTML, `CNAME`, aliases; `build` bakes `VITE_PROCTOR_URL`, seals the document with its Content-Security-Policy and emits `robots.txt` and `manifest.webmanifest`; `serve` proxies the gateway routes to the dev proctor |
| `📦️packages/🟦️typescript` | `@teaching/architecture-course`: `package.json`, `📋️project.json`, `📜️script.ts` |
| `🧪️tests/🧪️course/🟦️.ts` | the course and every quiz validate in the TS core and against the draft-07 contract (ajv); the material module ships exactly these documents; every badge for perfection asks for medium or harder |
| `🧪️tests/🧪️deploy/🟦️.ts` | `🚀️deploy/🔣️.json` holds to its schema (ajv); no deployment file drifts from it and seeded drifts are found; the Dockerfile, `compose.yaml` and the workflow (parsed with `yaml`), the Caddyfile, the CDN artifact check and the bundle for the proctor host (its `.env` and steps) hold what the runbook promises |
| `🧪️tests/🧱️local-stack/🟦️.ts` | waiting for a server, stopping an owned command, and the static origin of the rehearsal (against Vite's preview server) |
| `🧪️tests/🐾️pet-cast/🟦️.ts` | the pets fit the quizzes: every species and the ensemble of `../🐾️pets` validate (ajv and the pets product), grounds exist in the quiz files, every quiz and the home screen have a cast; every state is reachable and leads back, tricks and gear have their clips, the chemistry names what exists and looks and rests within sane bounds (see [Pets](#pets)) |
| `🧱️stack/🟦️.ts` | the local stack: `dev` (proctor and site in one terminal) and the parts the end-to-end gate boots its stacks from |
| `🎭️e2e/` | the end-to-end gate (`🟦️.ts`), its Playwright projects (`🎚️config`) and the learner the specs drive (`🚶️learner`) |
| `🚀️deploy/` | `🔣️.json` (hosts, image, port) and its contract (`🧬️schema/🔣️.json`), the runtime-only `Dockerfile` and context allowlist (`Dockerfile.dockerignore`), the bounded tar encoder and content selector (`📦️image/🟦️.ts`), `compose.yaml`, `Caddyfile` and the operator verbs (`🟦️.ts`): `publish`, `docker-image-build`, `docker-image-check`, `docker-stack-check`, `docker-stack-bundle`, `docker-image-publish`, `deploy-check` |

## Subject Quizzes

Energy is joined by five authored bilingual quizzes: parametric design (domains, dependencies, complexity, radar profiles and automation), Grasshopper (canvas terminology, casting, trees and list matching), Excel (workbook terminology, command outputs and copied references), BIM (data and information, object orientation and coordination), and optimization (objectives and Pareto dominance). Native spreadsheet and node canvas previews show the exercise data alongside the answer controls; named scroll regions, semantic tables, textual wire relations and visible highlights support keyboard and screen-reader use. Question pools rotate five alternatives per semantic slot. Existing release dates still govern public access; the explicit `?preview=1` URL argument enables author review.

Die fünf weiteren zweisprachigen Quizze behandeln Parametrik, Grasshopper, Excel, BIM und Optimierung. Tabellen- und Canvas-Mockups zeigen konkrete Übungsdaten neben den Antwortfeldern. Benannte Scrollbereiche, semantische Tabellen, textuelle Verbindungen und sichtbare Markierungen unterstützen Tastatur und Screenreader. Die vorhandene Freigabeplanung gilt weiterhin; `?preview=1` ermöglicht die Autorenansicht.

## Challenges

A learner plays every run at one of four challenges, chosen on the quiz's page (the device remembers the choice; `medium`
at first). The course's introduction only names them, in one short paragraph that fits a phone screen; the rules live in the course core (`CHALLENGE_RULES`), so
the proctor and the device decide alike, and the quiz files say nothing about them, so their revisions stay.

| Challenge | The keys | While playing | Points per quiz at most |
|---|---|---|---|
| easy | shown: the ladder of values a sorting is placed on, the cards of a matching, category descriptions and diagram numbers | beside a value placed farther off than its set's reach — on a logarithmic scale a factor of 1000, or half the orders of magnitude the values span where that is less; on a linear scale half their range — a question doubts the relation the learner's own keys claim between it and another item (preferably one placed right and familiar, the one whose relation is the most wrong), naming items by their short labels: a claim the wrong way round as "Are you sure “Burning tea light” is higher in power than “Kettle”?", amounts that add up as "Are you sure 10 × “Person sitting still” together only add up to the power of 1 × “Kettle”?" (the keys claim too little) or "Are you sure it takes 1,000 × “Burning tea light” to add up to the power of 1 × “Kettle”?" (too much), other quantities as "…only / really 1,000 times as high in U-value as…", linear ones as "…only / really 5 °C higher in … than…", always naming the quantity (German "in puncto U-Wert"), huge counts in words or as "1.1 × 10¹⁶"; beside a misplaced item of a classification: whether it is higher or lower than a standard placed right on one axis of the spider profile it was put into, or fits that profile with the axis at its value, else whether it and another item belong to the same or to different categories, else whether it belongs to the category it was put into, with that category's description. At most three hints per task, the most wrong first. A hint never states the truth and never says only "too high" or "how many" | 100 |
| medium | shown | nothing | 200 |
| hard | hidden: a typed estimate per value to sort or match, in any spelling of its unit (`MW` and `mw` are megawatts, `gw` is gigawatts) or chosen from that unit's list; descriptions and diagram numbers gone | an estimate beyond the reach scores as a miss | 300 |
| expert | hidden, as hard | every task runs against its own clock from *Start the clock*; the run may be submitted with tasks unanswered, which score as misses | 400 |

A run earns its score times the points of its challenge; per quiz the run with the most points counts, and the
leaderboard sums those. Every badge of this course but `completionist` asks for a perfect result at medium or harder
(`"challenge": "medium"` on its rule), so the hints of easy earn none.

## Develop

Every command of this site is a target of the project `@teaching/architecture-course` (manifest `📦️packages/🟦️typescript/📋️project.json`, router `📦️packages/🟦️typescript/📜️script.ts`). The neutral build entry runs it: `repo [--tool=nx|bazel] run @teaching/architecture-course:<target>[:<configuration>] [-- <arguments>]`. Nx with Bun is the default; Bazel executes the same graph with `--tool=bazel` (or `SEMIO_BUILD_TOOL=bazel`). Bazel on macOS needs an ASCII checkout path. The [build chapter](../../../🧰️framework/🛍️products/🦑️repo/README.md#-build-and-run) documents both implementations, the cache rules and the recovery steps; never call `nx`, `bazel`, raw `cargo` or `rustc` yourself.

The dashboard is the developer command surface: start `repo dashboard`, choose **New Task** (`Ctrl+B n`), and search for `architecture-course` plus the operation. Select the owning `@teaching/architecture-course` target and complete its parameter form. The id of the dashboard command is the `<project>:<target>` id used below, and the global `build-tool` axis of the form selects Nx or Bazel for the same task. Its twenty-one registered targets include the four assignment builds, `test-assignment`, preflight and CI browser preparation; CI uses the same targets. Once a server reports readiness, choose **Open ready address** (`Ctrl+B u`) from its task.

### Prerequisites

| Need | How | Needed by |
|---|---|---|
| Pinned build tools | `repo tools setup nx` (Bazel: `repo tools setup bazel`, both: `all`; `repo run workspace:setup` includes it) | every target |
| Dependencies | `repo dependencies sync --all`; after any `package.json` edit run `repo dependencies lock --all` first, and never a plain `bun install` | every target |
| Host check | `repo preflight`; the target `@teaching/architecture-course:preflight` runs the same generic check (the Linux rules are under *Compiler runner* in [Deploy](#deploy)) | before the cache partitions are created |
| Rust for the proctor | no unmanaged installation: the toolchain of `rust-toolchain.toml` and `repo cargo --store=shared`, never raw `cargo`; a first proctor build takes minutes | `dev`, `check`, `test-e2e` (its proctor build still runs first; `--proctor <executable>` only makes the gate run that executable instead of the fresh build), `docker-image-build` |
| Chromium for Playwright | `test-e2e` installs the revision the installed `playwright-core` names into `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright` when it is missing, which is a download; `repo run workspace:deps-browsers` does that ahead. On Debian CI, `ci-browser-prepare` adds the system libraries (`playwright install-deps chromium`, noninteractive `sudo`) | `test-e2e`, `deploy-check` |
| Docker daemon | a running Docker Engine | `docker-image-build`, `docker-image-check`, `docker-image-publish`, `docker-stack-check`, `docker-stack-bundle`, `deploy-check` |
| Native Linux x64 | `docker-image-build` refuses every other host (`🚀️deploy/🐳️docker-image/🟦️.ts`); the release path therefore runs on the Debian 12 x64 runner of the workflow (*Compiler runner* in [Deploy](#deploy)) | `docker-image-build`, and `docker-image-publish`, `deploy-check` after it |
| Release mode | `publish`, `docker-image-build`, `docker-image-publish`, `deploy-check` and the `rehearsal` topology need the original build mode `release`: add `--configuration=release` (or the suffix `:release`, or `SEMIO_BUILD_MODE=release`); the dashboard form supplies it as the required build mode | release path only |

### Commands

All targets live in the project `@teaching/architecture-course` and run `repo ./📜️script.ts <target>` in `📦️packages/🟦️typescript`. `assets` and `tokens` below are the dependencies `@semio-tech/assets:build` and `@semio-tech/ui-styling-tokens:generate`, which the tool runs first; `@teaching/proctor:build` is the cached build of the proctor.

| Command (`repo run …`) | What it does | Runs after | Cache | Port |
|---|---|---|---|---|
| `@teaching/architecture-course:dev` | the proctor and the site together ([below](#one-command-for-backend-and-frontend)); parameters `steady=true` (a flag: sets `TEACHING_ARCHITECTURE_COURSE_WATCH=off`, so neither the site nor the proctor follows source edits) and `stack=beside` (a second, independent stack beside the first, with its data in `.🧬semio/🎓️teaching/proctor-beside`) | assets, tokens, `@teaching/proctor:build`, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | never (continuous) | `8791` and `6061`; `beside`: `8793` and `6063` |
| `@teaching/architecture-course:dev-site` | the site alone; it proxies the gateway routes to whatever proctor answers on `PROCTOR_PORT` | assets, tokens, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | never (continuous) | `6061` (`TEACHING_ARCHITECTURE_COURSE_PORT`) |
| `@teaching/architecture-course:build` | the site for the proctor named by `PROCTOR_URL` (else the production proctor), in the caller's build mode, published into the products store | assets, tokens, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | yes: its output is the store receipt `.🧾️store/build.json`; a hit restores the receipt and the backend verifies the store content, anything else rebuilds | |
| `@teaching/architecture-course:publish` | verifies the release site `build` published and stages the CDN artifact at `dist/release/pages/course` (release mode); builds nothing itself | assets, tokens, `build` | never (the workspace name policy forbids replaying `publish`; `build` is the cached part) | |
| `@teaching/architecture-course:test` | the tests; the level is an argument (`-- quick` is the default, `long` and `exhaustive` go deeper) | | yes | |
| `@teaching/architecture-course:typecheck` | the entry, the Vite configuration, the stack, the deploy verbs, the end-to-end gate and every test and spec against the compiler | the generated bindings it reads (`@semio-tech/framework-rs:generate`, `ui-contract-rs:generate`, `ui-rs:generate`, `framework-actor-rs:typegen`), assets, tokens | yes | |
| `@teaching/architecture-course:test-assignment` | the localized assignment semantics and the published PDF transport contract ([Course Assignment Documents](#course-assignment-documents)) | | yes: inputs are the project files and the `assignment` sources | |
| `@teaching/architecture-course:build-parametrization-en` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-parametrization-de` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-typology-en` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-highrise-en` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-typology-de` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-highrise-de` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-heating-cooling-en` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-heating-cooling-de` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-llm-en` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:build-llm-de` | one assignment PDF in one language through the managed Print compiler ([Course Assignment Documents](#course-assignment-documents)); no arguments | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (not assets or tokens) | yes: inputs are the `assignment` sources and the build mode; the output is the document directory of the Print store for that build mode | |
| `@teaching/architecture-course:check` | `proctor check` on the course and every quiz it names | `@teaching/proctor:build` | yes: inputs are the project files, the receipt of the proctor build, the test level and budgets, and `PROCTOR_COURSE` | |
| `@teaching/architecture-course:test-e2e` | the end-to-end gate ([below](#end-to-end-gate)) | assets, tokens, `@teaching/proctor:build`, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | never | fresh OS-selected loopback ports |
| `@teaching/architecture-course:preflight`, `ci-browser-prepare` | generic host check; Chromium's Debian system packages | | never | |
| `@teaching/architecture-course:docker-image-build`, `docker-image-check`, `docker-image-publish`, `docker-stack-check`, `docker-stack-bundle` | the proctor image and its stack ([Proof of concept by hand](#proof-of-concept-by-hand), [Deploy](#deploy)); `docker-stack-check` takes `tag`, `http-port` (`18080`), `https-port` (`18443`) and `keep`, `docker-stack-bundle` takes `tag` and `out` | `docker-image-build`: `@teaching/proctor:build` | never | |
| `@teaching/architecture-course:deploy-check` | the [readiness gate](#readiness-gate) | assets, tokens, `typecheck`, `publish`, `@teaching/proctor:build` | never | |

A target is cached only when its manifest says `cache: true` and declares explicit inputs: `test`, `test-assignment`, `typecheck`, `check`, `build` (whose output is a store receipt) and the four assignment builds (whose output is the Print document directory). Everything else always reruns, under Nx and under Bazel alike, because it serves until stopped, drives a browser or Docker, or publishes into a store or a directory the tool does not own. Under Bazel a cached target is an action with its declared inputs and outputs and uses Bazel's action cache; a target whose manifest does not allow replay is executed every time. The proctor's own `build` and `test` are cached too (`repo run @teaching/proctor:build`, [proctor README](../../🛂️proctor/README.md)).

### The chain

```bash
repo tools setup all                                                     # once per host
repo dependencies sync --all                                             # once per checkout and after every lockfile change
repo run @teaching/architecture-course:typecheck                         # cached
repo run @teaching/architecture-course:test                              # cached; add -- long for the deeper level
repo run @teaching/architecture-course:dev                               # proctor 8791 and site 6061, until stopped
repo run workspace:deps-browsers                                         # optional: Chromium ahead of the first gate
repo run @teaching/architecture-course:test-e2e -- --topology dev        # the dev topology on fresh ports
repo run @teaching/architecture-course:test-e2e --configuration=release  # both topologies; the rehearsal needs release
repo run @teaching/architecture-course:test-e2e --configuration=release -- --topology rehearsal   # the rehearsal alone
repo --tool=bazel run @teaching/architecture-course:test                 # the same graph under Bazel
repo run @teaching/architecture-course:deploy-check --configuration=release   # Linux x64 with Docker: the release gate
```

The dashboard registry (`metadata.semio.dashboard` of `📦️packages/🟦️typescript/📋️project.json`, validated against the schema `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🎮️registry/🔣️.json`) holds what the forms and the daemon know about these targets:

| Entry | Content |
|---|---|
| readiness | `dev` and `dev-site` report ready on port `6061` (`TEACHING_ARCHITECTURE_COURSE_PORT`) |
| compound `course-with-proctor` | verb `dev`, stops together: `@teaching/proctor:dev`, then `@teaching/architecture-course:dev` (dashboard id `compound:@teaching/architecture-course/course-with-proctor`) |
| parameter `execution-mode` | `release` by default (`SEMIO_BUILD_MODE=release`) on `publish`, `test-e2e`, `docker-image-build`, `docker-image-publish` and `deploy-check` |
| parameters of `test-e2e` | `topology` (`both`, `dev`, `rehearsal`), `serial`, `keep`, `proctor`, `grep`, `project`, `headed`, `workers`; Playwright words go in **Arguments** |
| parameters of `dev` | `steady`, `stack=beside` |
| global axes | `build-tool` (Nx or Bazel), `cache` (use, skip local, skip all) and `build-mode`, offered on every verb that runs build tasks ([Command registry](../../../🧰️framework/🛍️products/🦑️repo/README.md#-command-registry)) |

Not yet verified: no run of this chain under either tool is recorded for this documentation. The target names, dependencies, ports, cache flags and registry entries above are read from the manifest, the router and the sources on 2026-10-20. On 2026-10-25 (wave 1025f) `typecheck`, `test`, `check` (which builds the proctor first) and `build` of the course ran green on the Bazel route; `dev`, `test-e2e` and the image path have no recorded green run yet. The GitHub workflow `build-system.yml` runs `@teaching/architecture-course:test` under both tools and has not run yet. Static checks of 2026-10-20: `playwright test --list`, started with Bun, enumerates 76 tests in 16 files; the Vite configuration resolves under both of Vite's config loaders for `build` and `serve`; the gate, the stack, the deploy and the learner scripts bundle without error; Playwright browsers are downloaded by `repo run workspace:deps-browsers` into `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`.

Choose `@teaching/architecture-course:dev` for the stack on port 6061. To inspect a steady second stack, enable `steady` and choose `stack=beside` in its dashboard parameter form; it uses port 6063. The beside stack keeps its proctor data in `.🧬semio/🎓️teaching/proctor-beside`, so the two stacks never share a store.

The parameters are plain environment, so the neutral command line expresses them the same way under Nx and Bazel (a configuration such as `dev:beside` is not available: configurations are the build modes `prototype` and `release`). Both tools read the readiness from the same declaration (`metadata.semio.dashboard.ready`) and resolve its port from the environment of the run, so a beside stack reports ready on port 6063:

```
TEACHING_ARCHITECTURE_COURSE_WATCH=off repo --tool=bazel run @teaching/architecture-course:dev
TEACHING_ARCHITECTURE_COURSE_PORT=6063 PROCTOR_PORT=8793 PROCTOR_DATA="$PWD/.🧬semio/🎓️teaching/proctor-beside" repo --tool=bazel run @teaching/architecture-course:dev
```

The stack prints `… is ready after … ms` with the address only after that address answered. Ctrl+C or a cancelled run stops the proctor and the site with their process trees and frees their ports.

### One command for backend and frontend

`dev` (`🧱️stack/🟦️.ts`) runs the whole stack in one terminal:

1. A proctor that already answers `GET /instance` on `PROCTOR_PORT` is reused, and never stopped by this command; when
   it serves another quiz contract than the site (an older build, say), the command says so in one `[WARN]` line — the
   site then sends it nothing and keeps everything on the device — and stopping it and running `dev` again builds the
   current one. Otherwise the proctor is built (a first build takes minutes; a progress line follows every ten seconds) and launched
   with the defaults of `@teaching/proctor:dev`: the same data directory `.🧬semio/🎓️teaching/proctor-dev/` and this course.
   That directory is disposable development data. When it holds a database of a storage format this proctor does not read
   (the proctor refuses such a file, and there is no migration), `dev` and `@teaching/proctor:dev` move it aside to
   `.🧬semio/🎓️teaching/proctor-dev.v<format>-<time>/`, start with empty data and say so in one line; delete what was moved
   aside when you do not need it. A directory you named yourself with `PROCTOR_DATA` is never touched: the command ends
   at once with one line that names it and says how to go on. To reset development data at any time, stop the proctor and
   delete `.🧬semio/🎓️teaching/proctor-dev/`.
2. The command waits until the proctor answers ready. If the proctor exits first, the command fails and says so.
3. The site's dev server starts (`dev-site`). A site that already answers on its port is reused the same way.
4. The proctor this command launched is supervised, each step said in one `[stack]` line. Whenever a Rust source of a
   crate it is built from changes (the teaching workspace's Cargo manifests name those crates), it is built
   anew while the running one serves and then launched in its place — a build that fails leaves the running one
   serving; whenever the course or one of its quizzes changes, it is launched anew; whenever it ends by itself, it is
   launched again after one second, then ever more patiently, at most every half minute. Every such swap is a short
   absence of the proctor, which the site tolerates like any other. `TEACHING_ARCHITECTURE_COURSE_WATCH=off` stops the
   following (and the site's reloads).
5. Select the stack's dashboard task and choose **Stop** (`Ctrl+B c`) to cancel the original invocation and stop both and every process they started. If the site exits, the
   proctor is stopped as well.

The dev server and Playwright workers run on the configured Node runtime; Bun installs packages and `repo` runs the tasks (Nx by default, Bazel with `--tool=bazel`; see the [build chapter](../../../🧰️framework/🛍️products/🦑️repo/README.md#-build-and-run)).
The dev site bakes no proctor origin and proxies `/instance`, `/commands`, `/queries`, `/actors` (WebSocket event streams
included) and `/scopes` to `http://127.0.0.1:${PROCTOR_PORT:-8791}`, so the browser talks to one origin in dev. A proctor
that goes away while a socket is proxied never takes the dev server along, also under Bun 1.3, whose sockets lack the
`destroySoon` the proxy ends them with (`semioServeUpgradeVitePlugin`).

### End-to-end gate

`test-e2e` (`🎭️e2e/🟦️.ts`) boots throw-away stacks and drives the real site in Chromium with Playwright. It never touches
the dev ports or the dev data.

| Topology | Site | Proctor |
|---|---|---|
| `dev` | the dev server on a fresh loopback port, one origin through the proxy | development mode on another fresh loopback port |
| `rehearsal` | the release build with its fresh proctor origin baked in, served as static files on a fresh loopback port the way a CDN serves them | production mode on its own fresh port, granting exactly that run's static site origin |

Choose `@teaching/architecture-course:test-e2e` in the dashboard's **New Task** form. Both topologies run by default,
side by side, with the original release mode supplied by the target's default parameter. Select the topology,
serial scheduling, retained artifacts and existing proctor in the form. Test name, project, browser window and worker
controls configure Playwright; additional Playwright options go in **Arguments**.

| Dashboard form selection | Selection |
|---|---|
| `topology=rehearsal` | the release rehearsal only |
| `topology=dev`, test name pattern `leaderboard` | one spec against the dev stack |
| Enable `serial` and `keep` | one topology after the other; retain the run directory |
| Set `proctor` | diagnose an absolute or workspace-relative executable path; this does not prove production of the checkout's native artifact |

For automation, course options precede an explicit `--` forwarding boundary, for example
`--topology dev -- --grep "leaderboard"`; on the command line everything after the first `--` of `repo` reaches the gate, so the whole call is
`repo run @teaching/architecture-course:test-e2e -- --topology dev -- --grep "leaderboard"`. The dashboard inserts that boundary before its Playwright fields and
Arguments. Words after it remain unchanged, including `dev`, `rehearsal` and option-looking filter values.
The gate owns Playwright's output, configuration, reporters, and last-run file; arguments cannot replace them. Retries are limited to `0–999` and repeat-each to `1–999` so their filename suffixes stay within the diagnostic path budget.

The release document's Content-Security-Policy is part of the rehearsal: its `connect-src` names the baked proctor origin,
and any violation fails the spec that caused it. The dev server of the `dev` topology has its own dependency cache and does
not watch the sources, so an edit during a run never reloads a page under test.

Every stack selects OS-assigned ports for an isolated test origin.

The specs live in `🧪️tests/` beside the node tests, one directory each, and share the learner of
`🎭️e2e/🚶️learner/🟦️.ts`. Every answer is computed from the quiz sources by item id, and a spec fails on any console
error, page error, failed request or policy violation it did not announce.

Each topology runs with one Playwright worker. Multi-user journeys already open several learner contexts; the default
keeps independent heavy browser journeys within the host's socket and rendering budget. `--workers <n>` overrides it
for either one topology or both. Every configured case still runs, without retries. A step that does not see what it
expects fails after twenty seconds; a whole test may take ten minutes.

| Spec | What a learner does |
|---|---|
| `🚀️site-boot` | the site loads and shows the introduction in German and, once chosen, in English (runs first, so a cold dev server is warm for the others) |
| `🪪️first-visit` | introduction, then anonymous, pseudonym or name; a known pseudonym recalls its progress on a fresh device; switching identity asks first |
| `🥞️layered-home` | root, topic, and question grids; the live screen-sized pages behind glass, pointer pan, crisp hover and focus, opening zoom, populated scheduled topic previews, direct hashes, one-level Escape and Up, and navigation through the trail |
| `🎯️quiz-runs` | every quiz to a perfect score and every badge; one mistake per task for partial credit (the classification mistake is dragged with the mouse) |
| `⛰️challenge-levels` | physics at every challenge: easy with the keys on the ladder and, beside each value placed far off until it is fixed, a question asserted by its structure with items named by their short labels (extremes exchanged: the order question without a number, the larger first, against an item placed right; the two largest exchanged: "together only add up to" and "it takes", no long digit runs), exactly three on a sorting placed upside down, nothing general anywhere (100 points, no badge); easy on a matching (both exchanged cards asked for their order, on two quantities the one named, in German "in puncto Heizlast") and on spider profiles (above or below a standard placed right on the named axis, else the profile's value), in English and German; medium (200 points and the physics badges), hard with typed guesses (300 points; one guess far off costs score and shows as a miss), expert behind a clock per task driven past its deadline with Playwright's page clock (read-only, open tasks score nothing, points of 400) |
| `🏆️live-leaderboard` | rows ordered by total, arriving on a watching device without a reload; the same learners on today's, this week's and this month's leaderboard and on the one of the quiz they played; a column heading clicked to sort |
| `🗣️both-languages` | every screen, the document's language and title and the notice of what is stored in English and German, switched both ways; the site speaks its own language (`site.language`: German) whatever the browser lists and never asks for one, and an explicit choice is kept |
| `🐕️pet-walk` | the pets: on the home screen within seconds, hidden from assistive technology and never a hit target of their own; a click says hello, then asks for a trick, then for a purr; picked up, a pet hangs and, let go high, opens its parachute and lands; circling a pet changes its state; no two pets overlap during a lively minute with drags; a control under a pet keeps its click; the settings' play group and the footer switch work by keyboard; the cast of a quiz on its page and in its run; `still` and `off`; reduced motion as the default only (still pets that answer no hand until the learner chooses, calm pets that walk afterwards) |
| `📱️phone` | 375 × 812: home as the same grid swiped page by page along both axes, one quiz played |
| `📐️adaptive-layout` | project `layout`: on a phone, a tablet, a desktop and a wide desktop (the devices of the shared vectors) every part of a quiz run is laid out for its room: what belongs together stands on one line where it fits and below where it does not, pools and value cards beside the drop targets on wide tasks, results as records on narrow cards, nothing wider than its card, and every observed layout matches the tier the shared vectors give for its width |
| `👥️shared-presence` | two devices: online count, cursors, what the other thinks, what everyone answered (runs alone) |
| `📲️cross-device-presence` | a phone, a tablet and a desktop: cursors and touches seen across devices, following each other (runs alone) |
| `🔌️connection-shortage` | a reload mid-run; the proctor stopped and started again mid-run (runs alone) |
| `📴️proctor-away` | the proctor stopped before a learner ever arrives: a pseudonym taken, a quiz played to its score, feedback and badges, the result kept over a reload, all on the device; the proctor started again: the connection calms, a fresh device finds the same learner with the same result; a pseudonym the proctor already knew continues as its holder (runs alone) |
| `🛟️proctor-faults` | the proctor dies between every two tasks of an expert run and in the moment the run is submitted: full points, no notice, a fresh device finds the run; a proctor of an older contract (its `GET /instance` answered one version lower in the browser) is sent no command and no query while the device decides a whole run, one of a newer contract shows the page out of date with a reload, and once they agree everything arrives (runs alone) |

Each run keeps its stacks under the git-ignored `.🧬semio/🎓️teaching/architecture-course-e2e/<run>/` and deletes that
directory when it passes. A failed run keeps it — the proctor and site logs per topology, and compact wave directories with Playwright's
traces and screenshots — and prints its path. Runs use exclusive six-character names; wave directories combine `d` (dev), `ds` (dev shared), `dx` (dev exclusive), or `r` (rehearsal) with `b` (boot), `s` (shared), or `x` (exclusive). The gate reserves room for Playwright's retained files within the 256-character path budget and refuses an output root that is too long. Chromium is taken from `PLAYWRIGHT_BROWSERS_PATH`, else from the repo's
tool cache, and is downloaded once if it is missing.

When `SEMIO_TICKET_DIR` selects an existing repository ticket, run directories instead live beneath that ticket's
`🗑️generated/`. The same cleanup and failure-report behavior applies; a destination outside the ticket tree is refused.

### Pets

The site hands the quiz its pets: `🟦️.ts` passes `pets: () => import("../🐾️pets/🟦️.ts")…` to `mountCourse`, and the quiz
fetches that menagerie together with the render target (`@semio-tech/pets-react`) only for a learner whose preference is
not `off`. The menagerie is the architecture one ([`../🐾️pets`](../🐾️pets/README.md)): twenty species, each the
likeness of a thing the quiz items are about, their bonds, and one cast for the home screen and one per quiz, so the pets
on screen fit the topic. They stand on the top edges of the cards and on the floor of the window, keep clear of text and
controls, rest during a run and never take a click; the preferences offer `off`, `still`, `calm` (the default) and
`lively`, and a device that asks for reduced motion gets them motionless until its learner chooses — a choice made in
the preferences or with the switch on every screen holds whatever the device asks for.

| What | Where |
|---|---|
| species, ensemble (bonds, casts), roster and how to add a pet | `../🐾️pets/` and its README |
| the quiz's glue (preference, scene, lazy loading, mounting) | `🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/🐾️pets` |
| the model and the layer | `🧰️framework/🛍️products/🐾️pets` (`@semio-tech/pets`, `@semio-tech/pets-react`) |
| judging rigs and casts by eye | the pets-react workbench's architecture menagerie: `🎓️teaching/🏛️architecture/🐾️pets/🟦️.ts`; its workbench parameters are `stories-port=6074` and that `menagerie` path |

In a release build the pets are four lazy script chunks and one lazy stylesheet beside the entry (the menagerie, the
render target with the model, their shared constants, the half of the quiz's glue that comes with the pets — the layer
as the quiz sets it up and "Play with the pets" —, the paints), all content-hashed under `assets/` and loaded from
the site's own origin, so the document's Content-Security-Policy needs nothing new and the entry script budget is not
charged with them. `🧪️tests/🐾️pet-cast` holds the menagerie to the quiz files; `🧪️tests/🐕️pet-walk` drives the pets in
both topologies of the end-to-end gate.

## While the proctor is away

The site and the proctor are two deployments, and the site does not need the proctor to be there. It carries its material
(`📚️course/🟦️.ts`: the course and its quizzes, solutions included, as chunks of their own that the client fetches while it
already shows), so the quiz client has the proctor's own deciders on the device (the deputy, see the quiz product's README, *While the proctor is away*):

| The proctor | What a learner gets |
|---|---|
| answers | everything is decided by the proctor, as before; the header says *All answers saved* |
| does not answer (not deployed yet, down, behind a firewall the learner is outside of, no network) | the course shows at once; a learner takes an identity, starts quizzes, answers, submits, sees the score, the feedback and the badges — decided and saved in the browser's storage. The header says *Course server not reachable – everything is saved on this device* (with the number of commands still to send), the leaderboard shows this device's own standing and says so, the others online and what they answered are not there |
| answers again | everything waiting is sent in the order it happened, each command once; the proctor decides it again and its views replace the device's (its clock, its score). A pseudonym or name the proctor already knew continues as its holder, and the learner is told |
| serves another quiz contract (an older deployment, a newer one the page predates) | it is sent nothing and treated as away, as above; a newer proctor shows *This page is older than the quiz server* with *Reload page*. Once the two agree — the proctor or the page was replaced — everything waiting arrives |
| dies again and again, also in the middle of a submission | nothing is lost and nothing is told: whatever it did not decide the device decides, and the proctor decides it again once it is back |

A learner waits at most three seconds for a proctor that says nothing before the device decides. What is saved on the
device stays there until the proctor has it: a learner who clears the browser's data before that loses it. The proctor
scores every run itself, so the leaderboard never trusts a device.

The gate proves it in a real browser in both topologies (`🧪️tests/📴️proctor-away`, `🧪️tests/🛟️proctor-faults`); the
unit proofs are in the quiz product (`🚶️journey-and-tabs`, `🧩️deputy-and-contract`, `🏔️challenge-session`, `🧷️run-truth`, `🫡️deputy-decisions`, `📬️outbox-delivery`,
`🤝️wire-version`).

## Proof of concept by hand

In the dashboard, choose **New Task**, search for `architecture-course`, and select the build, test or deployment preparation target.
The Docker host commands below describe operation of the published product on its host.

The split deployment without GitHub and without a registry: two directories, each carried to its place by hand. Stage
the site and the complete proctor stack:

| Dashboard command id | Prepared artifact |
|---|---|
| `@teaching/architecture-course:publish` | site at `dist/release/pages/course` |
| `@teaching/architecture-course:docker-image-build` | proctor image; its first build takes minutes |
| `@teaching/architecture-course:docker-stack-bundle` | complete stack at `dist/proctor` |

Image compilation uses the registered canonical Linux compiler environment, with the original invocation, source,
network and bounded native storage policies enforced. Its producer must be ABI-compatible with the pinned Debian 12
runtime. The public image command requires an actual Linux x64 process and a genuine release ELF64 producer;
the runtime context checks the ELF architecture against that producer. The command compiles a release proctor,
validates the checkout course, then retains its immutable artifact
reader while passing a finite runtime-only tar context to Docker on stdin. That context contains the executable,
exactly the course and its referenced quizzes, Compose/Caddy files and an empty owned data directory. No repository
source tree or compiler enters the image recipe. A final JSON-form `proctor check` runs inside the nonroot runtime,
so a loader, architecture or content mismatch fails the image build. Compilation requires the genuine whole-host
capacity reservation and releases it before packaging. Direct `docker build` against the checkout is not the image build interface.

Windows and macOS currently require the registered canonical Linux CI runner for this image command; Docker Desktop
alone does not supply original compiler invocation and bounded storage. A local Linux worker must establish those
same controls before it can be selected. The native producer and image/runtime gates still need to complete on that
runner before a release can be called deployable. The release compiler mode must already belong to the original invocation:
the publication, image build, image publication, readiness and E2E targets supply `SEMIO_BUILD_MODE=release` through
their dashboard parameter defaults.
The workflow supplies the same original mode; an explicit managed CI invocation can select `--configuration=release`.
The dev topology keeps the original mode, including when it runs beside the release rehearsal.

**1. The site.** Upload the content of `📦️packages/🟦️typescript/dist/release/pages/course` to the static host or CDN that serves
`https://architektur-und-technologie.de` ⚠️. Any static host works: the app addresses its pages by hash, so no
rewrite rule is needed; `_headers`, `CNAME` and `.nojekyll` are honoured where the host knows them and ignored elsewhere.
The build talks to `https://semio.iek.uni-hannover.de` and to nothing else (its Content-Security-Policy says so), and
the proctor grants exactly the origin `https://architektur-und-technologie.de`: served under another name, the
site needs that origin added to `PROCTOR_ALLOWED_ORIGINS` in the `.env` of the stack.

**2. The proctor.** `docker-stack-bundle` stages everything `semio.iek.uni-hannover.de` needs in
`📦️packages/🟦️typescript/dist/proctor` (`--out <directory>` stages elsewhere, `--tag <tag>` bundles another image tag):

| File | What |
|---|---|
| `compose.yaml`, `Caddyfile` | the stack from the image; staged compose binds the exact pinned Caddy content to its bundled local digest tag and forbids pulls for both services (an image built from other stack files than this checkout's is refused) |
| `.env` | pins `PROCTOR_TAG` to the bundled image and lists the other overrides (`PROCTOR_HOST`, `PROCTOR_ALLOWED_ORIGINS`, `COURSE_HTTP_PORT`, `COURSE_HTTPS_PORT`) as comments |
| `certificates/` | empty; the place for a certificate of your own |
| `proctor-image.tar` | one `docker save` containing `ghcr.io/usalu/architecture-course-proctor:<tag>` and the exact pinned Caddy image with its local digest tag |
| `README.txt` | the steps below |

Copy the directory to the machine ⚠️ (`scp -r dist/proctor <user>@semio.iek.uni-hannover.de:architecture-course`), then
there, in `~/architecture-course`, on `linux/amd64` with Docker Engine 25 or newer and its compose plugin 2.24 or newer:

1. `docker load --input proctor-image.tar`
2. The certificate, one of:
   - Let's Encrypt ⚠️, nothing to do: Caddy obtains and renews it once ports 80/tcp, 443/tcp and 443/udp of the machine are
     open from the internet.
   - Your own: one file `certificates/<any name>.pem` with the certificate and its full chain first and the private key
     after it, owned by root with mode `0600` (Caddy runs as root without any capability and does not start on a file
     it cannot read). Caddy serves it and orders none. After replacing it:
     `docker compose up --detach --force-recreate caddy`.
3. `docker compose up --detach --wait`
4. `curl --fail https://semio.iek.uni-hannover.de/instance` ⚠️ answers JSON that starts `{"id":"teaching-proctor"`.

`semio.iek.uni-hannover.de` resolves to 130.75.188.198, and on 2026-10-02 its ports 80 and 443 did not answer from
outside the university. Until the university firewall lets them in, Let's Encrypt cannot issue (supply a certificate
instead) and a learner outside the campus network does not reach the proctor at all, whatever the certificate.

The bundle was run on 2026-10-02 as the machine runs it (`docker load`, `docker compose up --detach --wait`, with
`PROCTOR_HOST=localhost` and Caddy's internal CA): `/instance` answered through Caddy, a preflight from
`https://architektur-und-technologie.de` was granted and one from a foreign origin was not. `docker-stack-check`
proves the supplied certificate: it mints one for `localhost` with another CA, puts it into `certificates/` and sees
Caddy serve exactly that one. Everything under [Deploy](#deploy) from *Update* on applies to this stack as it is; for an
update, stage a new bundle and take a backup. Copy the new `proctor-image.tar`, `compose.yaml` and `Caddyfile` into
that same directory, then set `PROCTOR_TAG` in the retained `.env` to the exact value from the new bundle's `.env`.
Keep the other overrides and `certificates/`, then repeat steps 1, 3 and 4. Loading an archive alone does not change
the image tag selected by the retained `.env`.

## Deploy

Two artifacts, released independently by one manual workflow (`.github/workflows/architecture-course.yml`) — or carried
by hand, see [Proof of concept by hand](#proof-of-concept-by-hand):

| Artifact | Where it runs | Built and proven by |
|---|---|---|
| the site: static files with `index.html`, `404.html` (the same document, for deep links), hashed `assets/`, `robots.txt`, `manifest.webmanifest`, `CNAME`, `.nojekyll`, `_headers` | a static CDN at `https://architektur-und-technologie.de` (GitHub Pages) | Dashboard target `@teaching/architecture-course:publish` with its release default |
| the proctor image `ghcr.io/usalu/architecture-course-proctor` as `sha-<12 commit hex>-<64 image-config hex>`, `<workspace version>` and `latest` | the university's Docker host at `https://semio.iek.uni-hannover.de`, behind Caddy | Dashboard targets `@teaching/architecture-course:docker-image-build`, `docker-image-check`, `docker-stack-check`, `docker-stack-bundle` and `docker-image-publish` |

`🚀️deploy/🔣️.json` is the one authored source of both hosts, the image repository and the port (contract:
`🚀️deploy/🧬️schema/🔣️.json`). The Dockerfile, `compose.yaml`, the `Caddyfile`, the workflow and this file repeat those
values because Docker, Caddy and GitHub read them there; `🧪️tests/🧪️deploy` and the readiness gate fail on any drift.

### Readiness gate

Choose `@teaching/architecture-course:deploy-check` in the dashboard with its release default to check whether the
checkout is ready to deploy. It needs a running Docker daemon, pushes and uploads nothing, announces every step with its
number, and stops at the first failure or at Ctrl+C (whatever a step created is removed):

The compiler and the site are not repeated by the gate. They are graph prerequisites of the target, so the tool runs them
first, caches them and reports each as a task of its own:

- `typecheck`: the sources pass the compiler: the entry, the Vite configuration, the stack, the deploy verbs, the
  end-to-end gate and every test and spec;
- `publish`, on top of the cached `build`: the site builds for the production proctor and is the CDN artifact: entry
  points, a document sealed by its Content-Security-Policy, hashed assets, no source map or development leftover, within
  the size budget (`COURSE_SITE_BUDGET`, `budget` of `🚀️deploy/🔣️.json`, pinned from the real release build: what the
  document runs — the entry script 250 000 B for `publish` and for `rehearsal`, the topology the end-to-end gate serves
  against its own proctor, and the stylesheet 60 000 B gzip — and 5 MB on disk besides the published assignment documents, which have 2.5 MB of their own; the development topology serves
  unbundled modules and has no entry chunk). A run with its results, the pets and the material are lazy chunks the first
  screen does not wait for, so they are not charged — the document merely hints every material chunk at low priority
  (`<link rel="modulepreload" fetchpriority="low">`, governed by `script-src`; a `prefetch` is blocked by `connect-src`),
  which runs nothing. On 2026-10-25 the entry weighed 239 674 B (it was 304 232 B
  while the five quizzes with their solutions, 62 kB gzip, were imported statically), the material chunks 68 213 B
  together (course 4 266 B, quizzes 5 746 – 20 126 B), and the other lazy chunks (the run, the results, the pets) between
  0.6 kB and 120 kB each.

The gate itself then runs six steps:

1. nothing drifted from `🚀️deploy/🔣️.json` (hosts, image, port, pinned base images and actions, targets named in docs);
2. the course and every quiz are valid in the Rust core (`proctor check`);
3. the proctor image builds;
4. the image is what it claims (labels, unprivileged account, no shell, the stack files inside) and serves the API as the
   site meets it, read-only and without capabilities;
5. the stack works exactly as a host gets it: the two stack files copied out of the image, TLS through Caddy, the
   hardening Docker applied, a backup while serving, an update without a failed request, a restore, a supplied
   certificate served instead of Caddy's own;
6. the end-to-end gate (`test-e2e`): the release build in a real browser against a production-mode proctor.

It ends with `ready to deploy`, and refuses before that while `site.legal` in `🚀️deploy/🔣️.json` names no imprint or no privacy notice. `publish` also refuses a `PROCTOR_URL` other than the production proctor: a rehearsal build is never published.

### What only the owner can do, in order

The Docker operator commands run against Docker Desktop (Linux engine, amd64) with PROCTOR_HOST=localhost; the workflow
needs the capable runner described below. Lines marked ⚠️ also need outward access (DNS, GitHub, the registry or a public certificate).

**0. The legal pages.** Put the two absolute `https://` URLs into `site.legal.imprint` and `site.legal.privacy` of
`🚀️deploy/🔣️.json` and commit; the footer links only what is set, the site must be built again afterwards (step 2.3),
and `publish` and the readiness gate refuse a release until both are there (the build itself works without them).

**1. DNS and the firewall.** Only the site name is in the owner's zone (at the provider of
`architektur-und-technologie.de`):

```
architektur-und-technologie.de.                              A      185.199.108.153
architektur-und-technologie.de.                              A      185.199.109.153
architektur-und-technologie.de.                              A      185.199.110.153
architektur-und-technologie.de.                              A      185.199.111.153
architektur-und-technologie.de.                              AAAA   2606:50c0:8000::153
architektur-und-technologie.de.                              AAAA   2606:50c0:8001::153
architektur-und-technologie.de.                              AAAA   2606:50c0:8002::153
architektur-und-technologie.de.                              AAAA   2606:50c0:8003::153
_github-pages-challenge-usalu.architektur-und-technologie.de.  TXT    <value shown by GitHub in step 2>
```

These apex records follow [GitHub Pages' custom-domain documentation](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site#configuring-an-apex-domain).
The apex needs these address records or the provider's `ALIAS`/`ANAME` pointing to `usalu.github.io`.

If that zone has `CAA` records, they must allow `letsencrypt.org` (GitHub Pages obtains its certificate there).

The proctor's name is the university's and exists: `semio.iek.uni-hannover.de` resolves to 130.75.188.198. What is
missing is the way in ⚠️: on 2026-10-02 ports 80 and 443 of that address did not answer from outside the university.
Ask the university's network operators to let 80/tcp, 443/tcp and 443/udp through to the machine. Without that, learners
outside the campus network do not reach the proctor, and Let's Encrypt cannot issue a certificate — then supply one
(step 3). A `CAA` record of `uni-hannover.de` that does not allow `letsencrypt.org` has the same effect.

**2. GitHub, once** ⚠️:

1. Account → Settings → Pages → *Add a domain* → `architektur-und-technologie.de`; create the `TXT` record it
   shows and press *Verify*. A verified domain cannot be claimed by another account's Pages site, and that host is the one
   origin the proctor grants.
2. Repository → Settings → Pages → *Source*: **GitHub Actions**; *Custom domain*: `architektur-und-technologie.de`;
   after the certificate is issued tick *Enforce HTTPS*. With this source the custom domain is this setting: the
   artifact's `CNAME` file is ignored. A site deployed from Actions is never run through Jekyll, so `.nojekyll` (which
   `upload-pages-artifact` may leave out, as it skips dot files) changes nothing there; the publish check keeps requiring it for hosts that would.
3. Configure the compiler runner below and set repository Actions variable `ARCHITECTURE_COURSE_RUNNER` to its actual runner label. The configuration job fails if this is absent; it has no standard-runner fallback.
4. Integrate the course workflow and source into the repository's configured default branch, then choose that branch
   in Actions → *architecture course* → *Run workflow* (both boxes ticked). The workflow reads the actual default branch
   from the repository event context and skips release jobs on any other branch. The shared `check` job runs the unit tests, typechecks the course and rehearses the learner journeys
   with a release site and the current checkout's proctor on separate origins. Either publication waits for that gate.
   The `site` job builds and verifies the production CDN artifact, which `pages` deploys; the `proctor` job builds the
   image once, checks the image and the stack and only then pushes `sha-<12 commit hex>-<64 image-config hex>`, `<version>` and `latest`, printing the digest and the rollback tag.
5. After the first push: profile → Packages → `architecture-course-proctor` → *Package settings* → *Change visibility* →
   **Public**, so the host pulls without credentials. (To keep it private instead, run `docker login ghcr.io` on the host
   once with a token that has `read:packages`.)

**Compiler runner.** Set repository Actions variable `ARCHITECTURE_COURSE_RUNNER` to the label of an actual dedicated
Debian 12 x64 runner for the current `linux/amd64` release. The shared `check` gate and both compiler jobs use it;
Pages deployment uses a standard runner. This baseline matches the pinned Debian 12 runtime; the image producer's
native Linux x64 guard, ELF64 checks and final runtime `proctor check` validate the actual architecture, loader and
course content. Docker Engine 25 or newer and Compose plugin 2.24 or newer must be available for the operator gates.
Noninteractive `sudo` must be available for CI's Chromium system-package preparation. The workflow invokes its
managed commands through `sudo env`, preserving the setup actions' pinned `PATH`, actual `HOME` and original
`SEMIO_BUILD_MODE=release` across dependency preparation and compilation.

The workflow first provisions the native `repo` executable: it reuses a working frontend, otherwise performs one
owned recovery under the original release environment, then requires native help and publishes its directory for
subsequent steps. Native `repo preflight` runs before ordinary dependency preparation. On Linux it
admits x64 or arm64, requires at least 8 GiB available on the filesystem that will hold the cache, finds actual `cc`
and `pkg-config`, and proves atomic directory exchange and a case-sensitive filesystem with bounded scratch probes.
The dashboard target `@teaching/architecture-course:preflight` invokes that same generic check. Course architecture
and pinned-runtime ABI validation belong to the image producer and runtime check described above.

Use a dedicated ephemeral runner with physical headroom for the original invocation's admitted partitions and
dependency storage. The generic free-space threshold is an early minimum; each bounded partition still enforces
its own actual capacity admission and physical usage. A persistent runner also needs headroom for existing images.
A thin VM's reported filesystem space does not establish free physical backing capacity. Keep sufficient free bytes
on the actual host volume as well as the guest filesystem; the final image check establishes runtime ABI compatibility.

After preflight the workflow uses `repo dependencies sync --all` for the authored lockfiles and owned dependency
storage. Native compilation provisions the sealed toolchain selected by `rust-toolchain.toml` through the existing
compiler owner; it does not depend on an unmanaged host Rust installation. Node and Bun are pinned by their setup
actions. The registered `@teaching/architecture-course:ci-browser-prepare` target installs Chromium's Debian system
dependencies under the original cancellation/deadline control. The E2E owner installs the exact Playwright browser
revision.

**3. The Docker host, once.** `semio.iek.uni-hannover.de`: a `linux/amd64` machine with Docker Engine 25 or newer and its
compose plugin (2.24 or newer), reachable on ports 80/tcp, 443/tcp and 443/udp. Its clock must be synchronised, because unlock times,
leaderboard windows and run clocks follow it: `timedatectl show -p NTPSynchronized` must print `NTPSynchronized=yes`
(install and enable `chrony` or `systemd-timesyncd` otherwise); `docker-stack-check` fails when the stack's `Date` differs
from the checking machine's by more than 5 s. With an `AAAA` record Docker must also hand Caddy the real client address
over IPv6: set `"userland-proxy": false` in `/etc/docker/daemon.json`, restart Docker, and check once, after a request
made with `curl -6`, that `docker compose logs proctor` shows no bridge-gateway address for it; otherwise every IPv6
learner shares one rate-limit bucket. The whole footprint is the directory `~/architecture-course` with two files, and both
come out of the image, of the exact release tag the workflow printed (`sha-<12 commit hex>-<64 image-config hex>`; the
tag has no default, so no host follows a mutable one):

```sh
mkdir -p ~/architecture-course && cd ~/architecture-course
export PROCTOR_TAG=<the sha- tag printed by docker-image-publish>
echo "PROCTOR_TAG=$PROCTOR_TAG" > .env
docker pull ghcr.io/usalu/architecture-course-proctor:$PROCTOR_TAG   # ⚠️ needs the published image
container=$(docker create ghcr.io/usalu/architecture-course-proctor:$PROCTOR_TAG) && docker cp "$container:/srv/course/deploy/." . && docker rm --volumes "$container"
docker compose up --detach --wait
```

(Without the registry the same directory comes from `docker-stack-bundle`, image included: see
[Proof of concept by hand](#proof-of-concept-by-hand).)

`docker compose up` starts the proctor (unprivileged, read-only root, no capabilities, reachable by Caddy only), a
one-shot `volumes-owner` that hands the Caddy and backup volumes to the unprivileged account, the `backup` service
(a verified copy of the database every 6 hours, the newest 28 kept, see [Backup and restore](#backup-and-restore)) and, once
the proctor is healthy, Caddy (unprivileged as well, binding ports 80 and 443 through the namespaced sysctl
`net.ipv4.ip_unprivileged_port_start`, no capability), which obtains and renews the certificate for the proctor host by itself ⚠️. Nothing is configured:
the image carries the production configuration. Overrides go into an `.env` file beside `compose.yaml`: `PROCTOR_HOST`,
`PROCTOR_TAG` (required), `PROCTOR_ALLOWED_ORIGINS`, `COURSE_HTTP_PORT`, `COURSE_HTTPS_PORT` (these five also from the environment),
`PROCTOR_BACKUP_EVERY`, `PROCTOR_BACKUP_KEEP`, `PROCTOR_BACKUP_DIR` and any other variable of the proctor — every service reads that file as its environment.

**A certificate of your own.** Where Let's Encrypt cannot reach the machine, put the certificate into the directory
`certificates` beside `compose.yaml` (Docker creates it at the first `up`) before, or any time after, the first start:

```sh
cat fullchain.pem privkey.pem | sudo tee certificates/semio.pem > /dev/null   # the chain first, the private key after it
sudo chown 65532:65532 certificates/semio.pem && sudo chmod 600 certificates/semio.pem
docker compose up --detach --force-recreate caddy
```

The file name is free as long as it ends in `.pem`. Caddy loads every such file at its start; with a certificate that
names the proctor host it serves that one and orders none (its log says `skipping automatic certificate management
because one or more matching certificates are already loaded`); for a host without one it goes on obtaining its own.
Caddy runs as 65532 without any capability, so it reads a file only as its owner or as everyone: a bundle it cannot read
(owned by root with mode `0600`, say) stops Caddy at its start with `permission denied`, and `docker compose logs
caddy` names the file. Renewal is yours: replace the file before the certificate expires and recreate `caddy` again.
A supplied bundle is served for `localhost` (`docker-stack-check`, mode `0644`) and for the proctor host's own name, no
order made; Docker Desktop does not carry a host file's owner into a bind mount, so the `chown` above is not rehearsed
there.

**4. Verify** ⚠️ (needs DNS, the open firewall and both deployments; run the `curl` lines from outside the university):

| Check | Expected |
|---|---|
| `curl --fail --silent https://semio.iek.uni-hannover.de/instance` | `200`, JSON starting `{"id":"teaching-proctor"` |
| `curl --silent --output /dev/null --write-out '%{http_code} %{redirect_url}\n' http://semio.iek.uni-hannover.de/instance` | `308 https://semio.iek.uni-hannover.de/instance` |
| `curl --silent --include --request OPTIONS --header 'Origin: https://architektur-und-technologie.de' --header 'Access-Control-Request-Method: POST' https://semio.iek.uni-hannover.de/queries` | `204` with `access-control-allow-origin: https://architektur-und-technologie.de` |
| `curl --silent --verbose --output /dev/null https://semio.iek.uni-hannover.de/instance 2>&1 \| grep -E 'issuer\|expire'` | the issuer you expect (Let's Encrypt, or the authority of the certificate you supplied) and an expiry date in the future |
| `docker compose ps` on the host | `proctor`, `backup` and `caddy` all `running` (`proctor` and `caddy` `healthy`) |
| `https://architektur-und-technologie.de` in a browser | the introduction, then a pseudonym, a quiz run and the leaderboard; the header shows *Connected*, the console is free of errors |
| `curl --head https://architektur-und-technologie.de/does-not-exist` | `404` with the site's document (GitHub Pages answers deep links with `404.html`) |
| `curl --head https://architektur-und-technologie.de/` | GitHub Pages sends `Strict-Transport-Security` once *Enforce HTTPS* is ticked on the verified domain; nothing else of `_headers` |
| `timedatectl show -p NTPSynchronized` on the host | `NTPSynchronized=yes` |

### Update

On the host, in `~/architecture-course`, after a workflow run pushed a new image:

```sh
docker compose exec -T proctor proctor backup - > "proctor-before-update-$(date +%Y-%m-%dT%H%M%S).sqlite"
docker compose images proctor
```

Then set `PROCTOR_TAG` in the retained `.env` to the intended release tag printed by the workflow.
Keep every other override. The following commands resolve that same selected image for the pull, stack extraction and start:

```sh
docker compose pull proctor   # ⚠️ needs the registry
image=$(docker compose config --images proctor)
container=$(docker create "$image") && docker cp "$container:/srv/course/deploy/." . && docker rm --volumes "$container"
docker compose up --detach --wait
```

The backup comes first: it is the only way back across a release that changed what the events mean. `docker compose images`
shows the image that was running. `pull` fetches the selected release, the temporary container supplies its stack files,
and `up` replaces only what changed. The volumes stay. Without the registry, copy `proctor-image.tar`, `compose.yaml` and the `Caddyfile`
of a new bundle (`docker-stack-bundle`) into the directory. Before `up`,
set `PROCTOR_TAG` in the retained `.env` to the exact value from the new bundle's `.env`.
Keep the other overrides and `certificates/`, and run `docker load --input proctor-image.tar` in place of the two fetch
lines. Then `up` selects the bundled release, including when its tag differs from the previous release. While the proctor
container is replaced, Caddy holds requests for up to 20 seconds instead of failing them, and the site keeps unsent
answers in its outbox. At boot the proctor validates the course,
refolds its read models when the course or the projector changed (the health check waits up to five minutes for that)
and then listens. A quiz whose file changed gets a new revision: an open run on the old revision can no longer record
answers (`course-revised`) and is voided when it is submitted or started again; submitted results, badges and the
leaderboard stay. Run the workflow's `site` job for a new client; the two parts are independent.

`docker compose up --detach` does not fetch a newer registry image (`pull_policy: missing`); it uses the selected image
already loaded on the host. Run it after a host reboot found the stack down.

### Rollback

Every release is also pushed as `sha-<first 12 commit hex>-<full 64 image-config digest hex>`. A different image built from the same commit gets a different rollback tag; the same image keeps its tag. Record the exact tag printed by publication and use it for rollback. This example shows the complete tag format:

```sh
PROCTOR_TAG=sha-0123456789ab-9d99a75171aea000c711b34c0e5e3f28d3d537dd99d110eafbfbc2bd8e52c2bf docker compose up --detach --wait
```

(or `PROCTOR_TAG=sha-…` in `.env`, so that the choice survives the next `up`). If the newer release wrote events the older
one does not know, restore the backup taken before the update as well. A proctor that meets a database of another storage
format refuses to start and names both formats; the data is untouched.

### Backup and restore

The whole state is `proctor.sqlite` (with its write-ahead log beside it while the proctor runs) on the volume
`architecture-course_proctor-data`. Events are the truth; every read model in the file can be rebuilt from them.
`caddy-data` holds the ACME account and the certificates Caddy obtained and can be re-issued; a certificate you supplied
lives in the directory `certificates`, not in a volume — keep its source elsewhere too.

```sh
docker compose exec -T proctor proctor backup - > "proctor-$(date +%Y-%m-%dT%H%M%S).sqlite"
```

is safe while the proctor serves: one read transaction writes a whole, consistent database without blocking a learner.
Keep copies off the host. From another machine one line takes the backup and brings it home ⚠️ (needs the host):

```sh
ssh <user>@semio.iek.uni-hannover.de 'cd ~/architecture-course && docker compose exec -T proctor proctor backup -' > "proctor-$(date +%Y-%m-%dT%H%M%S).sqlite"
```

and a scheduled one needs no cron: the `backup` service of the stack runs `proctor backup-schedule`, a verified copy
(`proctor-<UTC time>.sqlite`) every `PROCTOR_BACKUP_EVERY` (default `6h`), the newest `PROCTOR_BACKUP_KEEP` (default `28`) kept,
into the volume `architecture-course_proctor-backups`. Set `PROCTOR_BACKUP_DIR` in `.env` to a host path (for example a
mounted off-host disk or an NFS share the host owns) and the copies land there instead; the `volumes-owner` service
hands that directory to the unprivileged account. A copy on the same disk does not survive the disk: pull them off the
host (`docker run --rm -v architecture-course_proctor-backups:/b:ro -v "$PWD":/o busybox tar -C /b -cf /o/backups.tar .`
and `scp`), and look now and then at the newest file's age (`docker compose logs backup` shows each copy).

A backup holds what the learners entered (pseudonyms, names); treat it like the database.

Restore replaces the database of a stopped proctor. The proctor refuses a file that is not a whole proctor database,
and refuses while a proctor serves the volume:

```sh
docker compose stop proctor
docker compose run --rm -T --no-deps proctor restore - < proctor-2026-10-02T093000.sqlite
docker compose up --detach --wait
```

The read models never need care: the proctor refolds them at boot whenever the course or its projector changed. To
force it (after editing the database by hand, say), stop the proctor and run its `rebuild` once:

```sh
docker compose stop proctor
docker compose run --rm --no-deps proctor rebuild
docker compose up --detach --wait
```

### Erasing a learner on request

The proctor removes one learner — the events, the handles they hold, their scores and every read model that names them
— from the database of a stopped proctor. `--handle "<pseudonym or name>"`, `--tag <the 8 digits on the leaderboard>`
or `--learner <id>` selects; the dry run prints what would go and changes nothing:

```sh
docker compose stop proctor
docker compose run --rm --no-deps proctor erase --handle "Ada Lovelace" --dry-run
docker compose run --rm --no-deps proctor erase --handle "Ada Lovelace"
docker compose up --detach --wait
```

Backups taken before still hold that learner: delete them, or take them again.

### Pruning registrations nobody played under

Signing up needs no password, so registrations collect that nobody ever plays under — visitors who looked and left, or
a script. They cost disk and count against the proctor's cap of registrations (`PROCTOR_MAX_LEARNERS`, 100000); once
that cap is reached, new learners are refused until it is raised or pruned. The proctor removes, from the database of
a stopped proctor, every learner that never submitted a run and registered longer ago than `--older-than` (a whole
number and `m`, `h`, `d` or `w`: `36h`, `7d`, `2w`) together with the handles it holds, and nobody who played. The dry
run prints the counts — never a name — and changes nothing; a real run reports its progress, and Ctrl+C stops it
between two batches (run it again for the rest):

```sh
docker compose stop proctor
docker compose run --rm --no-deps proctor prune --older-than 7d --dry-run
docker compose run --rm --no-deps proctor prune --older-than 7d
docker compose up --detach --wait
```

Once a month is plenty: one client address may register 1200 learners at once and 100 more per hour
(`PROCTOR_LIMIT_SIGNUPS_BURST`, `PROCTOR_LIMIT_SIGNUPS_PER_HOUR`), so a single address needs 41 days to reach the cap,
and 100000 registrations weigh 170 to 650 MiB on the volume.

### Logs and limits

`docker compose logs --since 1h proctor caddy` (add `--follow` to watch). Docker keeps at most 5 × 10 MB per service. The
proctor logs its start, its stop and errors; Caddy logs certificate management and proxy errors. There is no access log:
neither service records client addresses, so the stack stores no personal data besides what learners enter. To trace an
abuse, add `log` to the site block of the `Caddyfile` and `docker compose up --detach` — and decide first how long those
addresses may be kept. The proctor is limited to 2 CPUs, 2 GiB (its working set plus what stalled presence sockets can hold: the 16 MiB/s presence budget for the 60 s a silent socket is kept) and 512 processes, Caddy to 1 CPU, 256 MiB and 256, so a
runaway process cannot take the host down. Its own request limits (per client address and in total), the sign-ups it
accepts per client address, its cap of registrations and the size of a request body are variables of the proctor
(`🎓️teaching/🛂️proctor/README.md`); set one in `.env` and both services follow.

Nothing watches the stack. Point an uptime monitor at `https://semio.iek.uni-hannover.de/instance` (expects `200`) —
one outside the university, so that it sees what a learner at home sees — and at the site, and look at the host's disk
now and then, and at the clock (`timedatectl show -p NTPSynchronized`): the database only grows, except by an erasure or a pruning. With a certificate of your own, let the
monitor warn before it expires: nothing renews it.

### When the certificate cannot be issued

Caddy retries by itself; `docker compose logs caddy | grep -i -E 'obtain|acme|challenge|error'` says why it fails.

1. `dig +short semio.iek.uni-hannover.de` must print the host's address, 130.75.188.198 (and `AAAA` only an address the
   host really answers on: a wrong `AAAA` record fails the challenge for IPv6-first validators).
2. Ports 80 and 443 must reach Caddy from the internet: `curl --head http://semio.iek.uni-hannover.de/` from a network
   outside the university must answer `308` from Caddy, not time out (the university firewall, the host firewall). This
   is the expected obstacle for this host.
3. A `CAA` record that does not allow `letsencrypt.org` forbids the issuance.
4. After many failed attempts Let's Encrypt rate-limits the host name for up to an hour; fix the cause first, then wait.
   Never delete the `caddy-data` volume to "retry": it holds the account and every issued certificate.

When the cause cannot be removed, supply a certificate (step 3 of [What only the owner can do](#what-only-the-owner-can-do-in-order)):
with it Caddy stops ordering.

`PROCTOR_HOST=localhost COURSE_HTTP_PORT=18080 COURSE_HTTPS_PORT=18443 docker compose up --detach --wait` on any machine runs
the same stack with Caddy's internal certificate authority, which is what `docker-stack-check` does.

### Never

`docker compose down --volumes` deletes the database and the certificates Caddy obtained. `docker compose down` (without
the flag) only removes the containers and keeps both.

### Staging, other CDNs, other architectures

- The site bakes its proctor origin at build time: `PROCTOR_URL`, else the production proctor. A staging site on another
  origin needs both: `PROCTOR_URL` when building it (`build` and the end-to-end gate accept it; `publish` refuses anything but
  the production proctor, so a rehearsal artifact never reaches the CDN), and its origin added, comma-separated, to
  `PROCTOR_ALLOWED_ORIGINS` on the proctor host.
- GitHub Pages cannot send response headers and caches every file for ten minutes. The document therefore carries its
  Content-Security-Policy and its referrer policy (`no-referrer`) as `meta` tags (scripts only from the site and by hash,
  connections only to the proctor), and the file `_headers` is ignored there: no `frame-ancestors`, no `X-Frame-Options`
  and no cache rules reach a visitor, and `Strict-Transport-Security` comes from GitHub's *Enforce HTTPS* alone (set it
  at the domain's DNS provider or a CDN in front if `includeSubDomains` or a longer lifetime is wanted). Besides,
  a visitor holding the old document for those minutes may ask for an asset the new deployment no longer has; a reload
  fixes it. The staged `dist/release/pages/course` also runs on CDNs that honour `_headers` (Cloudflare Pages, Netlify): there
  hashed assets are immutable, documents are revalidated, and every response forbids framing.
- The current public image command requires native Linux x64 and publishes `linux/amd64`; the configured compiler
  runner uses Debian 12 x64 for the pinned runtime ABI. Generic host preflight also admits ARM64. The lower-level image
  context validates the actual producer's matching ELF machine, while the public course image command retains its x64 guard.
- With an `AAAA` record, check once that the proctor sees real client addresses over IPv6 (Docker's userland proxy can
  replace them with the bridge gateway, which would put every IPv6 learner into one rate-limit bucket): set
  `"userland-proxy": false` in `/etc/docker/daemon.json` first, restart Docker, then `docker compose logs proctor` after a
  request made with `curl -6` must not show the bridge gateway as the client.

## 🇩🇪️ Deutsch

Dieses Kapitel ist die deutsche Fassung des Entwickler-Teils (*Develop*) dieser Datei. Die Betriebsanleitung für den Docker-Host und die Veröffentlichung (*Proof of concept by hand*, *Deploy* und alles darunter) steht ausführlich nur auf Englisch oben; hier folgt, was Entwicklerinnen und Entwickler dafür wissen müssen.

### Entwickeln

Jeder Befehl dieser Seite ist ein Target des Projekts `@teaching/architecture-course` (Manifest `📦️packages/🟦️typescript/📋️project.json`, Router `📦️packages/🟦️typescript/📜️script.ts`) und läuft über den werkzeugneutralen Build-Einstieg: `repo [--tool=nx|bazel] run @teaching/architecture-course:<target>[:<configuration>] [-- <Argumente>]`. Nx mit Bun ist der Standard; Bazel führt denselben Graphen mit `--tool=bazel` (oder `SEMIO_BUILD_TOOL=bazel`) aus. Bazel braucht unter macOS einen ASCII-Checkout-Pfad. Das [Build-Kapitel](../../../🧰️framework/🛍️products/🦑️repo/README.md#-deutsch) beschreibt beide Implementierungen, die Cache-Regeln und die Wiederherstellung; rufe weder `nx`, `bazel`, rohes `cargo` noch `rustc` selbst auf.

Die Kommandooberfläche ist das Dashboard: Starte `repo dashboard`, wähle **New Task** (`Ctrl+B n`) und suche nach `architecture-course` und der Operation. Wähle das Target `@teaching/architecture-course:…` und fülle das Parameterformular aus. Die Dashboard-Befehls-ID ist die unten verwendete ID `<Projekt>:<Target>`; die globale Achse `build-tool` im Formular wählt Nx oder Bazel für dieselbe Aufgabe. Die einundzwanzig registrierten Targets umfassen die vier Aufgaben-Builds, `test-assignment`, `preflight` und `ci-browser-prepare`; die CI nutzt dieselben Targets. Meldet ein Server Bereitschaft, öffnet **Open ready address** (`Ctrl+B u`) im Task-Menü die Adresse.

### Voraussetzungen

| Bedarf | Wie | Benötigt von |
|---|---|---|
| Gepinnte Build-Werkzeuge | `repo tools setup nx` (Bazel: `repo tools setup bazel`, beide: `all`; `repo run workspace:setup` enthält es) | jedes Target |
| Abhängigkeiten | `repo dependencies sync --all`; nach jeder Änderung einer `package.json` zuerst `repo dependencies lock --all`, nie ein einfaches `bun install` | jedes Target |
| Host-Prüfung | `repo preflight`; das Target `@teaching/architecture-course:preflight` führt dieselbe allgemeine Prüfung aus (die Linux-Regeln stehen unter *Compiler runner* in *Deploy*, englisch) | vor dem Anlegen der Cache-Partitionen |
| Rust für den Proctor | keine selbst verwaltete Installation: die Toolchain aus `rust-toolchain.toml` und `repo cargo --store=shared`, nie rohes `cargo`; der erste Proctor-Build dauert Minuten | `dev`, `check`, `test-e2e` (dessen Proctor-Build läuft trotzdem zuerst; `--proctor <Programmdatei>` lässt die Prüfung nur dieses Programm statt des frischen Builds ausführen), `docker-image-build` |
| Chromium für Playwright | `test-e2e` installiert die Revision, die das installierte `playwright-core` nennt, nach `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`, wenn sie fehlt (ein Download); `repo run workspace:deps-browsers` erledigt das vorab. Auf Debian-CI ergänzt `ci-browser-prepare` die Systembibliotheken (`playwright install-deps chromium`, nichtinteraktives `sudo`) | `test-e2e`, `deploy-check` |
| Docker-Daemon | ein laufender Docker Engine | `docker-image-build`, `docker-image-check`, `docker-image-publish`, `docker-stack-check`, `docker-stack-bundle`, `deploy-check` |
| Natives Linux x64 | `docker-image-build` lehnt jeden anderen Host ab (`🚀️deploy/🐳️docker-image/🟦️.ts`); der Release-Pfad läuft deshalb auf dem Debian-12-x64-Runner des Workflows | `docker-image-build` und danach `docker-image-publish`, `deploy-check` |
| Release-Modus | `publish`, `docker-image-build`, `docker-image-publish`, `deploy-check` und die Topologie `rehearsal` verlangen den ursprünglichen Build-Modus `release`: `--configuration=release` (oder das Suffix `:release`, oder `SEMIO_BUILD_MODE=release`) angeben; das Dashboard-Formular setzt ihn als erforderlichen Build-Modus | nur der Release-Pfad |

### Befehle

Alle Targets gehören zum Projekt `@teaching/architecture-course` und führen `repo ./📜️script.ts <target>` in `📦️packages/🟦️typescript` aus. `assets` und `tokens` sind die Abhängigkeiten `@semio-tech/assets:build` und `@semio-tech/ui-styling-tokens:generate`, die das Werkzeug zuerst ausführt; `@teaching/proctor:build` ist der gecachte Build des Proctors.

| Befehl (`repo run …`) | Was er tut | Läuft nach | Cache | Port |
|---|---|---|---|---|
| `@teaching/architecture-course:dev` | Proctor und Seite zusammen in einem Terminal; Parameter `steady=true` (Schalter: setzt `TEACHING_ARCHITECTURE_COURSE_WATCH=off`, sodass weder Seite noch Proctor Quelländerungen folgen) und `stack=beside` (ein zweiter, unabhängiger Stack daneben, seine Daten in `.🧬semio/🎓️teaching/proctor-beside`) | assets, tokens, `@teaching/proctor:build`, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | nie (dauerhaft) | `8791` und `6061`; `beside`: `8793` und `6063` |
| `@teaching/architecture-course:dev-site` | nur die Seite; sie leitet die Gateway-Routen an den Proctor weiter, der auf `PROCTOR_PORT` antwortet | assets, tokens, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | nie (dauerhaft) | `6061` (`TEACHING_ARCHITECTURE_COURSE_PORT`) |
| `@teaching/architecture-course:build` | die Seite für den Proctor aus `PROCTOR_URL` (sonst der Produktions-Proctor) im Build-Modus des Aufrufers, im Produkte-Store veröffentlicht | assets, tokens, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | ja: Ausgabe ist der Store-Beleg `.🧾️store/build.json`; ein Treffer stellt den Beleg wieder her, das Werkzeug prüft den Store-Inhalt, sonst wird neu gebaut | |
| `@teaching/architecture-course:publish` | prüft die Release-Seite, die `build` veröffentlicht hat, und legt das CDN-Artefakt unter `dist/release/pages/course` bereit (Release-Modus); baut selbst nichts | assets, tokens, `build` | nie (die Namensregel des Workspace verbietet das Wiedergeben von `publish`; `build` ist der gecachte Teil) | |
| `@teaching/architecture-course:test` | die Tests; die Stufe ist ein Argument (`-- quick` ist der Standard, `long` und `exhaustive` gehen tiefer) | | ja | |
| `@teaching/architecture-course:typecheck` | Einstieg, Vite-Konfiguration, Stack, Deploy-Verben, Ende-zu-Ende-Prüfung sowie jeder Test und jede Spec gegen den Compiler | die gelesenen generierten Bindungen (`@semio-tech/framework-rs:generate`, `ui-contract-rs:generate`, `ui-rs:generate`, `framework-actor-rs:typegen`), assets, tokens | ja | |
| `@teaching/architecture-course:test-assignment` | die lokalisierte Aufgabensemantik und der Vertrag des veröffentlichten PDF-Transports ([Course Assignment Documents](#course-assignment-documents), englisch) | | ja: Eingaben sind die Projektdateien und die `assignment`-Quellen | |
| `@teaching/architecture-course:build-parametrization-en` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-parametrization-de` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-typology-en` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-highrise-en` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-typology-de` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-highrise-de` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-heating-cooling-en` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-heating-cooling-de` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-llm-en` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:build-llm-de` | ein Aufgaben-PDF in einer Sprache über den verwalteten Print-Compiler ([Course Assignment Documents](#course-assignment-documents), englisch); keine Argumente | `@semio-tech/print:fonts`, `@semio-tech/print:deps-tectonic`, `@semio-tech/print:deps-tex`, `@semio-tech/print:generate` (nicht assets und tokens) | ja: Eingaben sind die `assignment`-Quellen und der Build-Modus; die Ausgabe ist das Dokumentverzeichnis des Print-Stores für diesen Build-Modus | |
| `@teaching/architecture-course:check` | `proctor check` auf dem Kurs und jedem genannten Quiz | `@teaching/proctor:build` | ja: Eingaben sind die Projektdateien, der Beleg des Proctor-Builds, Teststufe und Budgets sowie `PROCTOR_COURSE` | |
| `@teaching/architecture-course:test-e2e` | die Ende-zu-Ende-Prüfung (unten) | assets, tokens, `@teaching/proctor:build`, `@teaching/architecture-course:build-parametrization-en`, `@teaching/architecture-course:build-parametrization-de`, `@teaching/architecture-course:build-typology-en`, `@teaching/architecture-course:build-typology-de`, `@teaching/architecture-course:build-highrise-en`, `@teaching/architecture-course:build-highrise-de`, `@teaching/architecture-course:build-heating-cooling-en`, `@teaching/architecture-course:build-heating-cooling-de`, `@teaching/architecture-course:build-llm-en`, `@teaching/architecture-course:build-llm-de` | nie | frische, vom Betriebssystem gewählte Loopback-Ports |
| `@teaching/architecture-course:preflight`, `ci-browser-prepare` | allgemeine Host-Prüfung; Chromiums Debian-Systempakete | | nie | |
| `@teaching/architecture-course:docker-image-build`, `docker-image-check`, `docker-image-publish`, `docker-stack-check`, `docker-stack-bundle` | das Proctor-Image und sein Stack; `docker-stack-check` nimmt `tag`, `http-port` (`18080`), `https-port` (`18443`) und `keep`, `docker-stack-bundle` nimmt `tag` und `out` | `docker-image-build`: `@teaching/proctor:build` | nie | |
| `@teaching/architecture-course:deploy-check` | das Bereitschaftstor (*Readiness gate*, englisch oben) | assets, tokens, `typecheck`, `publish`, `@teaching/proctor:build` | nie | |

Ein Target ist nur gecacht, wenn sein Manifest `cache: true` sagt und ausdrückliche Eingaben deklariert: `test`, `test-assignment`, `typecheck`, `check`, `build` (dessen Ausgabe ein Store-Beleg ist) und die vier Aufgaben-Builds (deren Ausgabe das Print-Dokumentverzeichnis ist). Alles andere läuft immer neu, unter Nx wie unter Bazel, weil es bis zum Stoppen bedient, einen Browser oder Docker steuert oder in einen Store oder ein Verzeichnis schreibt, das dem Werkzeug nicht gehört. Unter Bazel ist ein gecachtes Target eine Aktion mit ihren deklarierten Ein- und Ausgaben und nutzt Bazels Aktions-Cache; ein Target, dessen Manifest keine Wiedergabe erlaubt, wird jedes Mal ausgeführt. Auch `build` und `test` des Proctors sind gecacht (`repo run @teaching/proctor:build`, [Proctor-README](../../🛂️proctor/README.md)).

### Die Kette

```bash
repo tools setup all                                                     # einmal je Host
repo dependencies sync --all                                             # einmal je Checkout und nach jeder Lockfile-Änderung
repo run @teaching/architecture-course:typecheck                         # gecacht
repo run @teaching/architecture-course:test                              # gecacht; mit -- long die tiefere Stufe
repo run @teaching/architecture-course:dev                               # Proctor 8791 und Seite 6061, bis zum Stoppen
repo run workspace:deps-browsers                                         # optional: Chromium vor der ersten Prüfung
repo run @teaching/architecture-course:test-e2e -- --topology dev        # die Dev-Topologie auf frischen Ports
repo run @teaching/architecture-course:test-e2e --configuration=release  # beide Topologien; die Generalprobe braucht release
repo run @teaching/architecture-course:test-e2e --configuration=release -- --topology rehearsal   # nur das Rehearsal
repo --tool=bazel run @teaching/architecture-course:test                 # derselbe Graph unter Bazel
repo run @teaching/architecture-course:deploy-check --configuration=release   # Linux x64 mit Docker: das Release-Tor
```

Das Dashboard-Register (`metadata.semio.dashboard` in `📦️packages/🟦️typescript/📋️project.json`, gegen das Schema `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧬️schema/🎮️registry/🔣️.json` geprüft) enthält, was Formulare und Daemon über diese Targets wissen:

| Eintrag | Inhalt |
|---|---|
| Bereitschaft | `dev` und `dev-site` melden sich auf Port `6061` (`TEACHING_ARCHITECTURE_COURSE_PORT`) bereit |
| Verbund `course-with-proctor` | Verb `dev`, gemeinsam gestoppt: `@teaching/proctor:dev`, dann `@teaching/architecture-course:dev` (Dashboard-ID `compound:@teaching/architecture-course/course-with-proctor`) |
| Parameter `execution-mode` | standardmäßig `release` (`SEMIO_BUILD_MODE=release`) bei `publish`, `test-e2e`, `docker-image-build`, `docker-image-publish` und `deploy-check` |
| Parameter von `test-e2e` | `topology` (`both`, `dev`, `rehearsal`), `serial`, `keep`, `proctor`, `grep`, `project`, `headed`, `workers`; Playwright-Wörter kommen in **Arguments** |
| Parameter von `dev` | `steady`, `stack=beside` |
| globale Achsen | `build-tool` (Nx oder Bazel), `cache` (nutzen, lokal überspringen, alles überspringen) und `build-mode`, angeboten bei jedem Verb, das Build-Tasks ausführt (siehe [Befehlsregister](../../../🧰️framework/🛍️products/🦑️repo/README.md#-deutsch)) |

### Ende-zu-Ende-Prüfung

`test-e2e` startet Wegwerf-Stacks und steuert die echte Seite mit Playwright in Chromium; Dev-Ports und Dev-Daten bleiben unberührt. Die Topologie `dev` nutzt den Dev-Server der Seite und einen Proctor im Entwicklungsmodus, jeweils auf einem frischen Loopback-Port; `rehearsal` prüft den Release-Build als statische Dateien gegen einen Proctor im Produktionsmodus, der genau den Ursprung dieser Seite zulässt. Standardmäßig laufen beide nebeneinander (`--serial` nacheinander), jeweils mit einem Playwright-Worker. Optionen des Kurses stehen vor dem ausdrücklichen `--`, Playwright-Argumente danach, zum Beispiel `--topology dev -- --grep "leaderboard"`. Ein fehlgeschlagener Lauf behält sein Verzeichnis unter `.🧬semio/🎓️teaching/architecture-course-e2e/<Lauf>/` (Logs, Traces, Screenshots) und gibt den Pfad aus. Ausführlich: *End-to-end gate* oben.

Die Parameter sind einfache Umgebungsvariablen und lassen sich daher in der neutralen Kommandozeile unter Nx und Bazel gleich ausdrücken (eine Konfiguration wie `dev:beside` gibt es nicht: Konfigurationen sind die Build-Modi `prototype` und `release`). Beide Werkzeuge lesen die Bereitschaft aus derselben Deklaration (`metadata.semio.dashboard.ready`) und lösen ihren Port aus der Umgebung des Laufs auf; ein Beside-Stack meldet sich also auf Port 6063 bereit:

```
TEACHING_ARCHITECTURE_COURSE_WATCH=off repo --tool=bazel run @teaching/architecture-course:dev
TEACHING_ARCHITECTURE_COURSE_PORT=6063 PROCTOR_PORT=8793 PROCTOR_DATA="$PWD/.🧬semio/🎓️teaching/proctor-beside" repo --tool=bazel run @teaching/architecture-course:dev
```

Der Stack gibt `… is ready after … ms` mit der Adresse erst aus, nachdem diese Adresse geantwortet hat. Strg+C oder ein abgebrochener Lauf beendet Proctor und Seite samt Prozessbäumen und gibt ihre Ports frei.

### Veröffentlichen

Der Release-Pfad ist `publish` (Seite), `docker-image-build`, `docker-image-check`, `docker-stack-check`, `docker-stack-bundle` und `docker-image-publish` (Proctor), zusammengefasst im Tor `deploy-check`. Er braucht den Release-Modus, einen laufenden Docker-Daemon und für das Image einen nativen Linux-x64-Host; der Workflow `.github/workflows/architecture-course.yml` nutzt dafür den Runner der Repository-Variable `ARCHITECTURE_COURSE_RUNNER`. Schritte, Rollback, Backup und Betrieb des Docker-Hosts beschreibt der englische Teil ab *Proof of concept by hand*.

Nicht verifiziert: Für diese Dokumentation ist kein Lauf dieser Kette unter einem der beiden Werkzeuge aufgezeichnet. Targetnamen, Abhängigkeiten, Ports, Cache-Flags und Registereinträge sind am 2026-10-20 aus Manifest, Router und Quellen gelesen. Am 2026-10-25 (Welle 1025f) liefen `typecheck`, `test`, `check` (das zuerst den Proctor baut) und `build` des Kurses auf der Bazel-Route grün; für `dev`, `test-e2e` und den Image-Pfad gibt es noch keinen aufgezeichneten grünen Lauf. Der GitHub-Workflow `build-system.yml` führt `@teaching/architecture-course:test` unter beiden Werkzeugen aus und ist noch nie gelaufen. Statische Prüfungen vom 2026-10-20: `playwright test --list`, mit Bun gestartet, zählt 76 Tests in 16 Dateien; die Vite-Konfiguration löst unter beiden Konfigurationsladern von Vite für `build` und `serve` auf; die Skripte von Gate, Stack, Deploy und Lernenden-Prüfung lassen sich ohne Fehler bündeln; die Playwright-Browser lädt `repo run workspace:deps-browsers` nach `.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`.

## Assignments and Learning Clips on the Home Overview

The root overview has an *Assignments* card (de: *Übungen*) and a *Learning Clips* card (de: *Lernclips*) beside the quizzes. The assignments card opens a card per assignment of `🔣️.json`; an assignment's page shows its PDF of the learner's language in an `<iframe>` of the site's own origin, with a download, a tab of its own and the way back, and loads nothing before it is opened. The release document therefore admits `frame-src 'self'` (and `object-src` stays `'none'`; `siteDocumentProblems` requires both), and `_headers` lets the site frame itself (`X-Frame-Options: SAMEORIGIN`, `frame-ancestors 'self'`) while no other origin may.

The clips card opens a card per `clips` entry of `🔣️.json`: one clip per video of `../⚡️energy/🎬️clip/🔣️.json`, its poster the still of the video's first chapter (`🖼️posters` beside each clip folder, 640 × 360 PNG) built as a content-hashed asset through `📚️course/🖼️posters/🟦️.ts`; a clip's `poster.file` names the entry there. The clips are hosted elsewhere: **add each clip's address as `urls` of its entry in `🔣️.json`**, `"urls": { "en": "https://…", "de": "https://…" }` (HTTPS, per language, either may be absent). A clip without an address for the learner's language shows its poster and *Coming soon*; one with it links to that site in a new tab. `🧪️tests/🎬️clips` holds the clips to the videos and the posters on disk; the posters have a budget of their own (`posterBytes` of `🚀️deploy/🔣️.json`).

Deutsch: Die Kursübersicht hat neben den Quizzen eine Karte *Übungen* und eine Karte *Lernclips*. Eine Übung zeigt ihr PDF in der Sprache der Lernenden in einem `<iframe>` derselben Herkunft mit Download, eigenem Tab und Weg zurück. Die Clips liegen anderswo: **Die Adresse jedes Clips kommt als `urls` in seinen Eintrag unter `clips` in `🔣️.json`** (`"urls": { "en": "https://…", "de": "https://…" }`); ohne Adresse zeigt der Clip sein Plakat und „Folgt bald“.

## Course Assignment Documents

Three assignments belong to the Parametric topic, one to the Energy topic and one to the AI topic, each declared in `🔣️.json` and authored in its own leaf with an English and a German main (`<language>.tex`, `<language>.content.tex`) on the shared `assignment` class. Shared Print macros and compilation remain framework-owned; `🏗️builder/📖️assignments` names every leaf's language-independent sources and publishes one PDF per explicitly selected language.

| Assignment | Leaf | Targets | Content |
|---|---|---|---|
| `parametrization` | `../📐️parametric/📝️assignment` | `build-parametrization-en`, `build-parametrization-de` | finger exercise: tables and graphs of sixteen Metabolism capsules after an assignment cover with the box, pyramid and elliptic cylinder of the worked example (`\AssignmentCoverShapes` in `geometry.tex`); canonical SVG icons become bounded PNG resources in managed compiler storage |
| `typology` | `../🏙️typology/📝️assignment` | `build-typology-en`, `build-typology-de` | Assignment 1: parametric design of a modular façade typology (parts A–D for dMA and NGS, grading, submission table grouped into A completed group layout, B layout drawings as single files, C models and data); three authored example axonometries (`schema-*.png`) |
| `highrise` | `../🌆️highrise/📝️assignment` | `build-highrise-en`, `build-highrise-de` | Assignment 2: individual parametric design of a modular high-rise aggregated from the façade modules of Assignment 1 (part A dMA: sectional axonometry, elevations, mini axonometries of aggregation logic and base plus three façade variants, GLB models; part B NGS: energy axonometry of the base with colour-coded calculation and cooling load surfaces, heating demand, cooling load and Pareto comparison of the complete aggregation, one performance CSV per evaluated variant; submission files); the cover is a shared TikZ drawing (`tower.tex`) of the base and three façade variants with identical massing (glazing ratio, horizontal overhangs, vertical lamellae) on a street grid with handcrafted, text-free staffage silhouettes (people in nine poses, five tree species, cars, van, articulated tram, bicycles, benches, lamps, bollards, planters) |
| `heating-cooling` | `../⚡️energy/📝️assignment` | `build-heating-cooling-en`, `build-heating-cooling-de` | finger exercise: annual heating demand, heating energy cost, solar cooling load and ventilation pipe diameter of a tiny home in Grasshopper; only geometry and CSV output are fixed, no energy values are prescribed; shared axonometry, coordinate table and CSV listing in `model.tex`, the axonometry is also the cover with the NGS partner, handed-out template `Fingerübung_Heizen+Kühlen.csv`, one CSV file under C models and data, upload on Stud.IP by Friday 10:00 |
| `llm` | `../🤖️ai/📝️assignment` | `build-llm-en`, `build-llm-de` | finger exercise: examine one thesis (an uninsulated reinforced-concrete house in Oulu) three times with a large language model, with a neutral, a positive and a negative prompt, and obtain a clean chain of arguments each time; logic digression with language-neutral formulas, two pages per prompt (`sheet.tex`), a 3D-modelled cover axonometry with staffage (`model.tex`) |

Run `repo run @teaching/architecture-course:build-parametrization-en`, `repo run @teaching/architecture-course:build-parametrization-de`, `repo run @teaching/architecture-course:build-typology-en`, `repo run @teaching/architecture-course:build-typology-de`, `repo run @teaching/architecture-course:build-highrise-en`, `repo run @teaching/architecture-course:build-highrise-de`, `repo run @teaching/architecture-course:build-heating-cooling-en`, `repo run @teaching/architecture-course:build-heating-cooling-de`, `repo run @teaching/architecture-course:build-llm-en` or `repo run @teaching/architecture-course:build-llm-de`. The normal `dev`, `dev-site` and `build` targets require all ten publications; `publish` consumes the course build. The browser receives the PDFs at `assignments/architecture-<topic>-<assignment>-<language>.pdf` through the retained authenticated build transport. Run `repo run @teaching/architecture-course:test-assignment` for every assignment's semantics, resource provenance and PDF delivery contracts.

All five assignments share the style of Assignment 2: an assignment cover with course facts and the LUH logo, a section tree from the brief to the submission, `SemioTable` tables whose column fractions sum to one, submission tables grouped into A (completed layout), B (layout drawings also as single files) and C (models and data), impersonal German and an English text that mirrors it.

Deutsch: Zum Kursthema Parametrik gehören die Fingerübung Parametrisierung Aufgabe 1 „Parametrischer Entwurf einer modularen Typologie“ und Aufgabe 2 „Parametrischer Entwurf eines modularen Hochhauses“, zum Kursthema Energie die Fingerübung Heizen + Kühlen, zum Kursthema KI die Fingerübung Large-Language-Models. Bearbeitbare Aufgabenquellen liegen beim jeweiligen Thema (`📐️parametric/📝️assignment`, `🏙️typology/📝️assignment`, `🌆️highrise/📝️assignment`, `⚡️energy/📝️assignment`, `🤖️ai/📝️assignment`); Print stellt die gemeinsamen Makros und den Compiler bereit. Die Sprachziele `build-parametrization-en|de`, `build-typology-en|de`, `build-highrise-en|de` `build-heating-cooling-en|de` und `build-llm-en|de` erzeugen die PDFs. Alle fünf Aufgaben folgen dem Stil von Aufgabe 2: Deckblatt mit Kursangaben und LUH-Logo, Gliederung von der Aufgabenstellung bis zur Abgabe, unpersönliches Deutsch und ein englischer Text, der ihm entspricht; Abgabetabellen sind nach A (ausgefülltes Layout), B (Grafiken aus dem Layout als Einzeldatei) und C (Modelle und Daten) gruppiert. Die regulären Entwicklungs- und Build-Ziele binden alle Fassungen ein; `test-assignment` prüft Inhalt und PDF-Transport. Generierte PDF-Dateien bleiben außerhalb der versionierten Quellen.
