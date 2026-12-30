# World 3D selected-border lookup

Detailed instance rendering previously scanned `selection.ids` for each instance whose border was not already requested by the edge or provisional flags. A populated multi-selection therefore repeated a linear roster scan per eligible instance. The existing interaction target precedence (`interactionId ?? id`) and raw selection semantics remain unchanged.

`World3dHost/🔗️instance-selection/🟦️.ts` now builds a set from the exact selected IDs; `World3dHost/🧱️instance-layers/🟦️.tsx` memoizes that lookup for the selection array and uses it for the actual border decision. Construction is linear in selected IDs and each membership check is expected constant time. This does not change loading, rendering ownership, or other selection rules.

The schema-validated neutral fixture compares the new lookup to the independent built-in array `includes` oracle, including missing targets; a 4,000-item tracked iterable confirms the roster is consumed once across 4,000 queries. The test was red before the export and now passes 2/2; existing instance-alias tests pass 3/3. No browser timing or fresh native artifact was measured.
