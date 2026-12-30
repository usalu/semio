# 🚨️ Policy analysis in Rust: plan

M = `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

## Facts that change the task

- The Rust catalog (`📜️statutes/🧬️schema/🔣️statutes.json`) declares 72 statutes; Rust detects 16. The missing ones are **56**, not 38: the earlier comparison looked only at some id prefixes, and 6 of its 38 ids are Go group names (`code/comment`, `code/docs`, …), not statutes.
- Rust `repo analyze` scans nothing. `🔗️graphql/🗄️fs-context` `analyze` only reads the breach cache; its default scope is `"compose"` (it parses to the whole repository). `statutes::analyze` is called by the dashboard and `autofix` only.
- Many Go statutes are metadata without a detector: no Go code ever emits them.

## Classification of the 56

### Port (19)

| Statutes | Rule kind | Why it still holds | Enforced elsewhere |
|---|---|---|---|
| `folder/name/*` (6): missing-emoji, generic-emoji, noncanonical-emoji-presentation, whitespace-after-emoji, emoji-not-unique, multiple-emojis | `path-name` | `taxonomy.json` `pathEmojiPolicy`; the emoji taxonomy of the tree | TS law `policyEmojiPrefixBreaches` (same ids; an oracle for us) |
| `file/name/*` (7): the same six and reserved-name-has-emoji | `path-name` | as above | as above |
| `folder/illegal/empty` | `empty-directory` | taxonomy: a folder exists for its content | Rust `repo clean` (workspace-cleanup `empty-folders`) removes them; nothing reports them |
| `dependency-boundary/import/direct-third-party` | `import-boundary` | CLAUDE.md: external libraries only behind an interface | TS lint, for UI bundles only |
| `system/ide-configuration` | `forbidden-path` | CLAUDE.md: MUST NOT use IDEs, zero-touch | no |
| `code/unicode/emoji-variation` | `codepoint` | taxonomy `variationSelectorPolicy` (U+FE0F required) | names only, by the taxonomy checks |
| `code/comment/inline`, `code/comment/block` | `comment-in-definition` | CLAUDE.md: MUST NOT comment **inside definitions** | no |

Narrowed against Go: Go flags every comment outside the header; CLAUDE.md forbids comments inside definitions. Rust findings must be a subset of Go's.

### Outdated, not ported (37)

| Statutes | Reason |
|---|---|
| `code/comment/jsdoc` | contradicts CLAUDE.md: links belong in native docstrings, which for TypeScript are JSDoc |
| `code/rust/region-comment-instead-of-mod` | contradicts the ported header and section statutes, which require regions in `.rs`; no rule asks for it |
| `code/doc/missing-readme` | 7 of 429 READMEs have the demanded `# 💯️Requirements`; about 8000 manifests would be flagged; docstrings replaced it |
| `code/file/missing-docs`, `code/section/missing-docs`, `code/definition/missing-docs` | same README convention; never had a detector |
| `code/file/missing-requirements`, `code/file/wrong-header-region-format`, `code/section/missing-requirements` | Requirements subregion: 0 of 1500 sampled TS files have one; never had a detector |
| `code/section/wrong-format`, `…/wrong-format/docs`, `…/summary/too-long-summary`, `…/requirements/split-block`, `code/definition/wrong-format` | never had a detector; the real cases are the specific section and docstring statutes already in Rust |
| `dev-docs/*` (11) | `AGENTS.md` has no `# Codebase` section, and `AGENTS.md` MUST NOT be edited |
| `sketchpad/*` (6) | no sketchpad source is left |
| `repo/missing-command`, `repo/missing-ticket-tracking` | read `go/repo/main.go`, which does not exist; parity is the command catalogue's job |
| `compose/import/no-ui-dependency`, `compose/description/*` (2) | no `compose.*` source is left |
| `file/illegal/use-godfile` | `📁️files.json` does not exist |

The 37 are listed under `retired` in the catalog with an English and German reason, so nobody counts them as missing; they leave the catalog in the change that removes the Go policies.

`code/unicode/emoji-variation` reports only and is not autofixable: rewriting an emoji can break a reference to a path other machines work on.

## Design

**Schema first.** The catalog document gets `rules`; `🔣️.json` gets one `$defs` entry per rule kind. A rule names its kind, the statutes it emits, its parameters and, per statute, `en` and `de` texts for summary, reason and solution. No Rust function per statute.

| Rule kind | Statutes | Input | Risk |
|---|---:|---|---|
| `path-name` | 13 | names of all entries, `taxonomy.json` | **high**: the reserved-name logic (fixed filename and directory contracts) differs between Go and TS |
| `empty-directory` | 1 | directory listing | low |
| `forbidden-path` | 1 | paths | low |
| `codepoint` | 1 | file text | low |
| `import-boundary` | 1 | file text, nearest manifest | medium: Go matches package names by fuzzy prefix; Rust matches the module root exactly and will report less |
| `comment-in-definition` | 2 | file text | **high**: needs a lexer that skips strings, per language; done last |

The 16 statutes already in Rust stay as they are and run per file inside the same walk.

**One walk.** The walk, stamp table and change journal of the todo index move into a crate that knows nothing about todos; it keeps a fact blob per file, produced by the caller. Todos and statutes are its two users, so the todo index tests prove the walker. A warm call reads the table and re-reads only moved files. Findings are emitted per file as they are found; the observer cancels.

**Risk of volume.** 149,000 tracked source files. The number of breaches is unknown until the first run; the warm target of under one second depends on it, so the facts are stored binary and measured at round 2.

## Proof

- Language-agnostic cases per rule kind (`📜️statutes/🧪️tests`), Rust adapter.
- Cross-check against the Go detectors while they exist.
- Independent oracle in Python (`📜️statutes/🔮️oracles/🐍️.py`) over the same cases, using `unicodedata`.

## Rounds

1. Rule schema, data (EN, DE), evaluators `path-name`, `empty-directory`, `forbidden-path`, `codepoint`, `import-boundary`, cases, oracle. Crate: `semio-framework-repo-statutes`.
2. Fact-walk crate; todos on it; statute scan; `analyze` wired with streaming and cancel. Crates: new one, `…-todos`, `…-statutes`, graphql fs-context, repo-cli verbs.
3. `comment-in-definition`; `autofix` for the autofixable rules.

## The 16 statutes Rust already had: for the user to decide

Measured on 2026-12-22 over 89,426 source files (ts, tsx, js, mjs, cjs, py, cs, go, rs); 20,981 of them use regions, 1,874 pass the header-region check. "Followed" is the share of the files the statute applies to that have no finding. Nothing is removed or switched off.

| Statute | Source of the rule | Files breaking it | Followed | Recommendation |
|---|---|---:|---:|---|
| `code/section/orphan-definition` | README "Use regions to structure your code" (advice) | 85,250 | 5 % | retire |
| `code/file/missing-header-region` | README: files "in general" start with a header | 87,552 | 2 % | retire |
| `code/definition/missing-summary` | none: CLAUDE.md says how a docstring starts, not that every definition has one | 61,641 | 31 % | retire |
| `code/definition/missing-requirements` | none | 59,267 | 34 % | retire |
| `code/requirements/implementation-syntax` | none; belongs to the Requirements section no file has | 1 | ~100 % | retire |
| `code/definition/wrong-format/not-native-docstring` | CLAUDE.md "native docstring format" | 7,730 | 91 % | keep |
| `code/file/missing-license` | LICENSE.md covers the repository; README lets a header state a license | 768 of 1,874 | 59 % | retire |
| `code/file/missing-contributors` | none | 194 of 1,874 | 90 % | retire |
| `code/file/missing-summary` | header convention only | 252 of 1,874 | 87 % | keep where a header exists |
| `code/file/wrong-license` | LICENSE.md | 8 of 1,874 | 99.6 % | keep |
| `code/section/missing-summary` | region convention | 2,845 of 20,981 | 86 % | keep where regions exist |
| `code/section/wrong-format/newline-after-region` | region convention | 925 of 20,981 | 96 % | keep |
| `code/section/missing-end-name` | region convention | 41 of 20,981 | 99.8 % | keep |
| `code/section/name-mismatch` | region convention | 34 of 20,981 | 99.8 % | keep |
| `code/section/empty` | region convention | 13 of 20,981 | 99.9 % | keep |
| `code/section/missing-start-name` | region convention | 1 of 20,981 | ~100 % | keep |

A file without any definition counts as following the definition statutes, so their real share is lower. A statute that would be worth adding instead of the two definition ones: "a docstring starts with an emoji that is unique in its file", which CLAUDE.md does demand.
