# Optional preview response evidence

The normal staged browser proof accepts --response-evidence. It records same-origin normalized paths, response status, Playwright resource kind and declared content length; browser Resource and Navigation Timing observations are a separate list, including transfer and encoded/decoded sizes. It asserts the successful same-origin declared total equals the proof's existing declared aggregate. No new request is issued, and the fresh-English branch is unchanged. The resulting preview-response-evidence.json is ticket-local proof output.

The neutral fixture exercises absent lengths, failed and foreign responses, decoded paths and timing records; the Bun test passed (20261228T134235474Z-68995-mujdsy), and the main harness passed a syntax check (20261228T134235468Z-68996-mdnvfj). No browser or build was run. Timing sizes are browser-reported observations and may reflect caching or unavailable timing rather than wire bytes.
