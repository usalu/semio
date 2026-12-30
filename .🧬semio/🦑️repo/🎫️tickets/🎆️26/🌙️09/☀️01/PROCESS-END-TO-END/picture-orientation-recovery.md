# Picture orientation source recovery

Restored missing `📷️picture-import/🧭️webp-orientation/🟦️.ts` exclusively from matching authenticated g1-m21 and g1-m07 bytes, SHA-256 `b60daaf38db299e25872019dff8a0309e33706150eb8b2601e6b72837f9306b4`. Its exports match the current picture-import consumer. The live test matches both peer tests byte-for-byte (`e15a5e77eec90df107f900f2b5905482999cfa7d1f8bf6e0236eb5af1c240e75`); g1-m01 and m02 hold different owner versions. Live consumer differs from peers in its separate preview-decoding implementation.

The actual Bun suite ran in `20261228T181811104Z-84064-jv09vm`: 16 passed, 2 failed. The WebP orientation and bounds test passed. Both failures are the existing single-decode preview expectations: live consumer decodes twice where the peer-matching test expects once. This separate consumer mismatch was not changed in the authorized missing-owner scope. An initial Vitest invocation was invalid for this Bun-test suite and is not included in the verdict.

The two single-decode failures were resolved in the live `📷️picture-import/🟦️.ts` by merging only the matching g1-m21 shared-raster preview path (peer consumer SHA-256 `4fda7b0046deb8e89accc0a5da692304aa25bb642824c50e6c23acf600df3e1d`). Both preview sizes now use one decoded raster and close it before original storage; compact-encoding failure is surfaced only if the original was successfully kept. Other live codec behavior and interfaces were preserved.

Full existing neutral-fixture and Sharp-backed picture-import suite passed 18/18 in `20261228T181931204Z-87931-gts3c8`, including orientation, original fallback, cancellation, preview bounds and single-decode behavior. No build was run.
