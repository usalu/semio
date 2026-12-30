# Row-action sweep schema recovery

Restored the missing JSON schema and language-neutral fixture from identical g1-m01 and g1-server copies. SHA-256 values: schema `62a6f3f0b1bcfded8036aaace91c4f81702cca99d45e6395a1cecea6642bdd33`, fixture `02dad1e7ca72a0d47061bbc238037bec5d8b43737991f8c2b756f42921f772be`. Existing TypeScript and Rust implementations and tests were preserved.

The focused TypeScript suite passed seven cases and 18 assertions with Ajv and Lodash as independent checks, receipt `20261227T072852326Z-59751-9fihze`. The Rust test consumes the same fixture; no native compilation was run.
