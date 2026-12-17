# EN 1998-4 Pipeline Seismic Analysis Methods

C98-47 / ST-26 computes the applied acceleration for the linear-elastic lateral-force method as 1.5 times the peak of the response spectrum applying at the identified support. The project route records an independently justified acceleration and its supporting rationale. The clause gives an acceptable value and leaves a documented alternative open. The editor reports both routes as informative quantities. [EN 1998-4:2006 §5.4.2(3), combined document page 513](https://gaprojekt.com/wp-content/uploads/2021/11/Eurocode-8-Design-of-structures-for-earthquake-resistance.pdf#page=513)

C98-48 / ST-27 combines force, moment, displacement, stress and strain response components from separate orthogonal seismic analyses. The calculator offers SRSS and the more adverse of both 100% and 30% combinations. It accepts signed effects from the two analyses, handles zero effects, and uses the existing EN 1998-1 envelope kernel. The matched location, component and analysis directions are recorded in the source field. Any missing pair remains unverified independently of the other components. The result is a maximum magnitude for each component. [EN 1998-4:2006 §5.4.2(4)P](https://gaprojekt.com/wp-content/uploads/2021/11/Eurocode-8-Design-of-structures-for-earthquake-resistance.pdf#page=513) · [EN 1998-1:2004 §4.3.3.5.1(2)–(3)](https://www.phd.eng.br/wp-content/uploads/2015/02/en.1998.1.2004.pdf#page=66)

Both cases appear in the above-ground pipeline section alongside the direction and spatial variability evidence workflow. Both are created with an unconfirmed analysis basis. The bilingual mounted scenarios compare the spectrum route to the project route and compare both orthogonal combinations on the same pair of forces.

| Verification | Result | Receipt |
| --- | --- | --- |
| Lateral acceleration independent SQLite | 15 cases passed | `20261213T091404556Z-33851-v6fu5v` |
| Lateral acceleration exact isolated Rust | 15 cases and three finite-domain probes passed | `20261213T091631005Z-35679-7ua4cu` |
| Orthogonal response independent SQLite | 18 cases, including scaled SRSS, passed | `20261213T092028263Z-38781-axk713` |
| Orthogonal response exact isolated Rust | 18 cases, one mixed result and six finite-domain probes passed | `20261213T092028334Z-38783-317r9i` |
| Registration parity | Two schema tests passed | `20261213T091935888Z-38159-rnnxz3` |
| Stock trace parity | All 15 families, EN 1998 at 102 rows | `20261213T091935891Z-38158-vrab58` |
| Six-file local suite | 113 passed, zero failed, 2,801 assertions and 57 hosted cases skipped | `20261213T091935888Z-38160-cu1tky` |

The isolated Rust tests execute the production evaluator and extracted existing formula where applicable. They substitute only the surrounding generic domain types. The authored integrated native tests and bilingual browser scenarios still need to run.
