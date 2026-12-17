# EN 1998-4 Above-Ground Pipeline Seismic Analysis

C98-44 / ST-23 adds two independent evidence checks to the bilingual above-ground pipeline overview. One records that seismic effects were assessed along two orthogonal directions and the worst combined response was derived. The other requires spatial variability when a valid length exceeds 600 m or either route trigger is present. Exactly 600 m only clears the spatial requirement when the survey documents absence of both route triggers. Missing evidence leaves the relevant check unverified. Results describe the documented assessment. [EN 1998-4:2006 §5.4.2(4)P–(5)P](https://gaprojekt.com/wp-content/uploads/2021/11/Eurocode-8-Design-of-structures-for-earthquake-resistance.pdf#page=513)

- Independent SQLite passed all 16 neutral fixture cases in `20261213T085615499Z-15497-xzx2cl`.
- The isolated exact Rust evaluator and report-row function passed those cases and two nonfinite probes in `20261213T085627005Z-15753-1tpvkp`. The harness substituted only the surrounding design-case input and evidence row types.
- Input schema parity passed two tests in `20261213T085627005Z-15755-3m3rax`. All 15 trace families verified, including 98 EN 1998 trace rows, in `20261213T085921962Z-19068-jpryxq`.
- The direct catalogue route, integrated native test and bilingual browser scenario are authored. The hosted scenario exercises the 600 m boundary then the required spatial assessment at 601 m. Integrated native and browser execution still need verification.
