# Norm Repository Laws, Content Fixes 2026-12-05

All four law groups now pass when run directly with `python3 -I 🐍️.py` or the case `LAWS` table (no host run, no Rust compile: the host is memory-starved).

| Law | Violation | Fix | Verdict |
| --- | --- | --- | --- |
| i18n-sinks | EN 1991 BB.10 steps, three EN 1992 outcomes (`ecm`, `nonstandard`, `row`) English only | added `.steps_de(..)` ("Mittelwert nach Tabelle BB.3", "Tabelle 3.1, 22 (f_cm/10)^0,3 GPa zwischen den Festigkeitsklassen", "Aus den Formeln berechnet", "Der Maximalwert über alle Klassen ist maßgebend.") | ok |
| remedy-law | EN 1998 `t1Rayleigh` branch `base.utilization(0,1)...build()` could not carry a remedy | the branch is constant by construction, so it now says `.status(CheckStatus::Pass)` | ok (566 sites, 0 findings, static 0) |
| ndp-registry-law | `ndp.din16798-1.occupancy.*` prefix did not equal the code family `EN 16798-1` | renamed to `ndp.en16798-1.occupancy.*` in the registry JSON, the din16798 row table, the din16798 artifact lookup and its compliance test; registry re-sorted by id, `NDP_TABLE` part order changed to din4108, din16798, en1990.. so the joined slice stays id-sorted for binary search | ok |
| ndp-adoption (verified-names-library), ndp-library-evidence (flags-backed) | 28 rows verified without a named library and version: 18 EN 1991 `fire-load-bb.*` / `fire-load-fractile.*`, 6 EN 1991 `alpha-a.de-*` / `alpha-n.de-*`, 4 EN 1993 `1-9.gamma-mf.*` | values and print locators kept (DIN EN 1991-1-2/NA Table BB.1, EN 1991-1-2 Table E.4, DIN EN 1991-1-1/NA, EN 1993-1-9 Table 3.1); no third-party library reproduces these tables, so the flags were demoted to `unverified` with a "Pending reviewer ... double-key against the print" evidence note (36 flags, top-level and per annex); the generated Rust rows lost their `.ver()`, `.ver_en()` or `.ver_de()` | ok |

## Risks

- Rust not compiled or run. Rows now report `unverified`, so DE-annex fire-load, `alpha_A`/`alpha_n` and EN 1993-1-9 fatigue checks can surface `UnverifiedBasis` where they surfaced a verified basis before. No Rust test cites these ids as verified (grep), but run the EN 1991, EN 1993 and compliance unit tests once on the host.
- The EN 1993 `gamma-mf` and EN 1991 `alpha-*` demotions are outside the four ids named in the request but required by the same law.
- The `ndp-registry` verdict and minimum scenarios were not run (they need the host context).
