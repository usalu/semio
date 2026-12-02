# EN 1992 fire choice labels

The field choice audit identified four raw-only labels: R30, R60, R90, and R120. The editor metadata and both aggregate and snapshot schemas now explain the fire resistance duration in English and German; wire values remain unchanged. No raw-only option labels were found in the EN 1992 input registry.

Run `repo tools exec --light python3 -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/en1992-fire-choice-verification.py` from the repository root to verify the static choices, schema parity, wire values, and registry labels.

Reference: [EU fire resistance classification](https://eur-lex.europa.eu/eli/reg_del/2024/1681/oj/eng).
