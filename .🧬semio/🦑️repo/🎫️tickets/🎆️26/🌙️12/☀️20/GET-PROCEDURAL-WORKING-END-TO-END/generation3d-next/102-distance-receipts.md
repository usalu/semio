# 102 · Distance search: receipts, progress, seamless faces

- Flow: `🧭️distance-search` runs each turn under the heap observer; receipts state requested and released bytes, an unfinished search is released by a counted close. The search tables are built by the first turn, so planning allocates nothing. `Distance` added to the work quote list.
- Progress: `SeparationJob::progress` (bounds closed on a log scale or pair budget share, never falling); flow reports it in thousandths, generation3d as the widget fraction.
- Seamless faces were wrong (the classifier sees a loop around the turn as an empty polygon, so cells inside were dropped): such faces are now classified by the side of the nearest trim segment (`left_of_nearest`, unit test).

Not compiled or run; patched Rust parses. Check: receipts against the retained law for `Distance` (cancel mid-search too); a turn above 16 MiB plus table growth fails; loop orientation on seamless faces assumes face on the left in parameters; `closest_point_on_face` still uses the old classifier for such faces.
