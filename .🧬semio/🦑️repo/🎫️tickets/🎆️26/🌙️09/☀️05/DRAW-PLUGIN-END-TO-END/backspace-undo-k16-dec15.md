# Backspace undo failure on k16 (layers-arrange step 33), Dec 15

## Verdict
Not reproducible; no product or harness change made. Treated as a load-induced flake of the harness' fixed-timing undo, not a deterministic regression from the k14..k16 changes.

## Failing run
`e2e-k16-layers-en.log`: `FAIL 33 ... (29218 ms) undo Backspace: last {"layers":1,"selected":0}`. Base was 1 layer, paste made 2, `Delete` + undo passed, `Backspace` removed the layer (roster check passed), then one `Mod+z` and the status stayed at 1 layer for the whole `until` window. The step took 29 s versus about 4.6 s normally, i.e. the run was starved (the machine reported a negative memory spare, load above 9, other builds running).

## Reruns (same k16 build, served at http://127.0.0.1:60598/ after the :56208 server was SIGTERMed)
| run | locale | result |
|---|---|---|
| bs-1-en | en | 38 passed, 0 failed |
| bs-2-en | en | 38 passed, 0 failed |
| bs-3-en | en | 38 passed, 0 failed |
| bs-1-de | de | 38 passed, 0 failed |
| bs-2-de | de | 38 passed, 0 failed |

Step 33 passed in each (about 4.6 s in en). 5 of 5 pass, including the Delete then Backspace undo chain.

## Reasoning
- The Delete path, which shares the command and undo machinery with Backspace, passed in the failing run, so the undo log itself works on k16.
- Backspace and Delete both reach the same deleteSelection command through the framework keybinding layer; the draw plugin has no Backspace-specific code.
- The only difference observed was the 6x longer step duration under heavy memory pressure, consistent with an undo keypress landing while the previous delete's snapshot pump was still settling.

## Residual risk / follow-up
If it recurs on an idle machine, rerun with `DRAW_ARRANGE_DELETE_TRACE=1` (already supported by step 33) and inspect `deleteTrace` in the report; then suspect `Forward::is_recorded` or `needs_pump` ordering. Not done here because it did not reproduce.
Generated bs-* outputs were removed.
