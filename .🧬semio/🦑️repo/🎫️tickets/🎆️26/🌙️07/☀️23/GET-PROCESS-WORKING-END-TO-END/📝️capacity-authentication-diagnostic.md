# Capacity Authentication Diagnostic

The growth port returned timeout when parent rebuild capacity authentication failed immediately. It now returns authentication for that refusal, and admission reports the reason in English and German. The existing parent-memory denial and its fallback eligibility remain unchanged. Actual deadline and cancellation handling are unchanged.

The focused admission growth suite passed 13 tests, including the language-neutral corpus checked by Ajv and a Python oracle. The actual host-capacity test passed with forged and missing parent plans returning authentication and no additional grants. The new broker regression failed before the change and passed afterward. The repo typecheck was blocked by the shared edit-health gate on unrelated edits.
