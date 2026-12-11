# Restored roof diffusion case from the DIN 4108 overview

D-40 still pointed to DINA-11 after the case had disappeared from the live construction catalogue. The case is available again with English and German inputs for figures 13 and 14, the identified roof, documented applicability, the selected layer and its diffusion resistance, and the water exposure for the layer 4 route. The result states only the layer exception supported by the selected route. [DIN NABau interpretation of 29 October 2024](https://www.din.de/resource/blob/73714/17ac9f70b02840c546fcc97662e50baa/auslegungen-zu-din-4108-3-data.pdf)

The original 13 neutral vectors pass against the restored production Rust decision and the independent SQLite oracle. The native case-catalogue integration test is queued. The Play scenario now exercises the link from the actual overview row to the new case in English and German. The current checks crate uses 3,951 of 4,000 active lines.

The normative trace generator now also rejects a design-case ID absent from the artifact's Rust source literals. A regression substitutes a missing case in a structurally valid D-40 record and verifies that the new check fails. The source check catches missing IDs, while native route and browser tests exercise actual catalogue registration and creation. All 15 trace documents passed the new check.
