# DIN EN 16798-17 noise, vibration and cross-talk evidence

[SmartLivingEPC D2.1, Table 17, PDF p. 96](https://www.smartlivingepc.eu/en/Project%20Results%20%20Documents/Deliverables/D2.1.pdf#page=96) identifies the probable cause where a ventilation system is considered to produce excessive noise or vibration or permit cross-talk between spaces. The table cites §6.4.2.10.1 and marks Method 1 applicable, Method 2 not applicable. A read-only scan of current DIN16798 Rust sources found no implementation for this item. This is a qualitative inspection observation, not an acoustic calculation or numerical threshold.

The scoped evidence is status (unknown, absent, present, inaccessible), observed scope or reason for absence, inspector's probable cause when present, and inspection reference. Partial records remain unverified. A documented absence is informational; inaccessibility, unknown method and unknown status are not defects or proof of compliance. Method 2 omits the result and retains inputs. No claim is made about other uninspected systems or regulatory noise limits.

## Implementation and verification

VE-43 implements the qualitative Method 1 report, typed optional evidence, SQLite retention, bilingual Properties and a staged bilingual hosted scenario including Method 2 hide/retain. Neutral TSV cases cover present, absence, inaccessible, missing cause and method selection. The independent SQLite/schema suite passes 49 tests and 292 assertions, run `20261213T070539451Z-76636-vp9b6d`; all-family trace passes with DIN16798 43, run `20261213T070539446Z-76638-hirdc9`. The hosted route transpiles, run `20261213T070730423Z-80555-0obzev`; actual hosted and native tests have not run. A light rustfmt attempt was cancelled while its wrapper waited for host capacity.
