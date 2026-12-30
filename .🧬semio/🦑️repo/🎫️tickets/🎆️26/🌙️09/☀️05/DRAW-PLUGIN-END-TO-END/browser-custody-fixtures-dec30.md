# Browser custody fixtures

Reservation tests now provide complete blob release receipts and assert that retired identities cannot be reused. Abandoned-reservation retry still proves the precise holder is released, then uses a fresh identity for successful publication and active-recovery coverage.

Focused Bun run 20261230T031758902Z-91167-2umh4i: 34 passed, four failed on concurrent production/schema work. The remaining cases concern a catalogue row coexisting with retirement, non-string identities, receipt-schema resolution and abort versus quota precedence. These failures were reported to the production owner; no production files were changed here.
