# German saved-document release gate

The retained `51705` reports belong to the older fd50 component. Earlier desktop and mobile examples, accessibility, pointer/model, English reopen and German storage refusal evidence does not establish a current authored candidate. The existing German Run check and mobile Examples do not test a successful German reload and saved-list reopen. The shared `reopen` helper already compares actual photo and Results rows before and after each open, checks a visible progress cover, and rejects persistent false failure.

Added the focused `shell-reopen-finished-german` gate, requiring a fresh `de-DE` context, both reload and saved-list routes, and the localized saved status after each. It uses the small shipped Finished Model sample and reuses the existing independent before/after content checks. Both the historical verifier and authored site journey require the step. The list-only diagnostic override is explicitly refused for this gate.

The independent Node assertion test passed, checking that the actual step requests `de-DE`, refuses the list-only override before creating a context, and is included in both verifier scripts. Journey `--list` includes the step; JavaScript and shell syntax checks passed. This is wiring validation, not a browser or native product pass.

A guarded attempt against historical `http://127.0.0.1:51705/` stopped before opening a browser because the fd50 witness raw core file was absent at its retained path. No matching bytes were substituted; no current-candidate result is claimed. A receipt-bound authored candidate must run this gate before release.

## Historical diagnostic attempt, 06:01 UTC

`🧪️german-reopen-historical.mjs` pins the historical `51705` index and worker SHA-256 values, verifies the four served compressed part digests, streams their gzip decoding into the exact fd50 core SHA-256 and 114,947,080-byte extent, and directly invokes the German reopen step with managed Chromium. It does not write a raw core file or produce a release marker. `node --check` passed.

The repository-managed request for 1,024 MB and one CPU remained queued for its 240-second bound because available memory was below the admission floor. At 210 seconds it reported a 369 MB shortfall and zero requests ahead. It timed out before launch, so no served chunk, browser interaction or product outcome was verified by this attempt.
