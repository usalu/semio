# Energy diff vocabulary recovery

Restored the central-air design array and portable-weather delta in the reference diff JSON schema and TypeScript vocabulary, and the matching portable-weather snapshot and native diff TypeScript types. These follow the existing Rust reference diff and snapshot representation.

The ticket-owned `energy-diff-data-path.ts` validates authored configure and portable-weather reference diffs with Ajv against the actual external schemas; it rejects incomplete designs and attached weather without a capture. Its TypeScript assertions verify the corresponding reference diff shape. The focused Bun test and TypeScript check passed.

Native execution and full release validation were not run as part of this focused change. The configure fixture currently resides in the existing air-system-design fixture directory; the separately prepared fixture relocation must update the test path when mounted.
