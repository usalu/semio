# EN 1993 Guarded Case Reconciler

`reconcile-en1993-case-fields.py` reports candidates without writes by default. With `--apply`, it verifies the retained local or shared SHA-256, compares the complete parsed document except the absent empty `cases` array, re-reads live bytes before writing and inserts only that array. It never rewinds an origin or writes unverified cases.

A guarded pass recovered 51 fields and blocked none (run 20261211T032952972Z-42213-zsw98q). The full JSON Schema case projection then passed for 733 before, 733 after and 717 diff fixtures (run 20261211T033000719Z-42539-76qeoo); a subsequent default-mode scan found no eligible or blocked cases. Later replica writes can still invalidate this observation.
