# Retained Overlay Source Cache Exclusion

The same-cut warm launch `20261221T214848474Z-6803-3vgfrq` failed in `materializePlaygroundSourceOverlayV1` with `dev.cut.playground-source-link-escapes-the-overlay-82ebf8`. The held 13ee snapshot's authenticated rows contain one non-dependency link, `CLAUDE.md → AGENTS.md`. Its excluded root `.cache/w/06d252514f`, however, contains a separately generated closed-workspace link farm pointing back into the held source; that directory was never a source-cut input.

The snapshot protocol excludes the source-root `.cache` independently of machine placement. The overlay copier compared each source path only with `machinePathV1(source, ".cache")`. With a separate `SEMIO_MACHINE_STATE_DIRECTORY` that resolves to the selected external machine store, leaving the cut's own excluded `.cache` eligible for copying. The existing overlay link-confinement walk then correctly refused the copied closed-workspace links.

The owner `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🪟️overlay/🟦️.ts` now excludes exactly `<source>/.cache` as well as the existing machine-state path. Its SHA-256 after the fix is `95f0fcd89071175afd64f2ae8268d0a7043394ac92c1c5879728ba9a2c6b62ea`. No other root exclusion or link allowance changed. The snapshot digest, strict verification, and outside-link refusal remain intact.

Adjacent tests `🧪️tests/cache-entry.test.ts`, `cache-entry.json`, and `cache-entry.schema.json` use actual retained-cut and overlay owners, neutral cases, Ajv, and an independent SQLite comparison. Pre-fix run `20261221T215524014Z-14937-0wr36h` reproduced the same link-escape refusal in the separate-state case. Post-fix run `20261221T215612456Z-16244-0cq5ve` passed both tests: default and separate selected state exclude the root cache but preserve an authored nested `.cache`, and an external tracked link still refuses. `repo limits --strict` passed for the owner and test.

The coordinator started a new same-cut launch after verifying the two implementation hashes. This test evidence does not establish that the live editor has started or that component compilation has completed.
