# EN 1998 catalogue provider recovery

The 02:06 UTC stock trace verifier reported missing catalogue providers for ST-12, AS-16 and AS-17. All three native evaluator functions and their existing tests were still present. The catalogue had lost three entries, their associated default and unresolved handling, and their bilingual input definitions. This could hide the checks from the normal design-case picker even when the artifact still compiled.

The retained g1-m05 catalogue and inputs, at the same replica frame, were compared to the exact live preimages. Only the missing cohort differed. The guarded restore `20261213T020840681Z-57819-zywdal` preserved both live preimages privately and reread the result as the retained bytes. The evaluator implementations and specification traces were left byte-for-byte as found. The stock all-family trace verifier then passed `20261213T020832491Z-55627-bmct6i`. Hosted case selection remains to be verified against a current signed artifact.

| Owner | Live preimage SHA-256 | Recovered SHA-256 |
| --- | --- | --- |
| Catalogue | `7ffb0bfeb667fa0aea9698a5dd516afd5dad590e12a7d02ce5eaeb0d2249a7bf` | `1870d47b4f7fe6a31a2313d794a9d38f55b7bd5d23e80b16bf4954351a9cf033` |
| Input vocabulary | `692057b0290d95ba6a77c5f19d5328fbe34a5dd80dc0dbd324977b9b85bd4f8e` | `6fa685aacbd8ba81ed042abff0dac4fe4b62a0f23d157dd13e66f99c3c0403d0` |
