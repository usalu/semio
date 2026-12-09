# Port A: `examples list|verify` to native Rust

## Crates
- `semio-framework-repo-discovery` (`🔍️discovery`): taxonomy, `discover_packages`, `strip_emoji`, `mapped_filename`, `surface_roots`, crate-entry resolution, ICU-approximating `locale_cmp`.
- `semio-framework-repo-command-examples` (`🎛️commands/📚️examples`): `run(context,args,out,err)->i32`, en/de via `context.say`, Ctrl-C returns 130, progress on stderr.
- Law files with Rust twins: breach type, `policySemioArtifactExamplesBreaches`, `policyDeadExampleLeafBreaches`, `policyEmptyExampleBreaches`.

## Verification
- 11 node-oracle vectors (fixture `🧫️fixtures/🔣️.json`): all match.
- Real repo: `discover_packages` equals the TS scan for all 4943 packages, in order (rows present in the oracle snapshot; later-added packages are filtered out).
- Real repo `examples list` output identical to TS. `verify` gives the same error as TS (an unresolved crate entry of an in-progress crate).

## Deleted
- `🎛️commands/📚️examples/🟦️.ts`, its inventory re-export, the package.json export `./inventory/commands/examples`, and the allowlist entry.

## Gaps
- Taxonomy is not audited. `locale_cmp` approximates ICU (non-ASCII letters/accents fall back to code point).
- Package discovery omits `collectPackageRoles` problems and the git-visibility predicate.
- Usage says `repo examples` instead of `repo ./📜️script.ts examples`; uncaught TS throws become `[examples] msg`, exit 1.
- German breach summaries are my translation.
- The TS oracle can no longer run (other agents' in-progress TS breaks node's type stripping), so the discovery oracle was not regenerated.
- Root `📜️script.ts` examples route left for the parent.
