# Dedicated Fleet Policy Audit

The fleet probe run `20261220T121312514Z-4435-tgyawd` used stored generation `bb3fec28b8de` and failed before remote dispatch when `dedicatedCommandTokens.includes` was called on an undefined value. The live policy projection had the same mismatch: it read the required dedicated transport exclusion, but the closed authored Policy schema and policy object lacked the field.

Read-only fleet mesh reads from g1-m14 and g1-m17 independently returned the same field contract: required, unique nonempty token array with pattern `^[a-z][a-z0-9-]{0,31}$`, and value `["test-rust"]`. Their schema SHA-256 values were `c8d80d16ef769b4c7982caeeef9751ccbc6bf7eb2b5a671c694557045f0fb3a8` and `f0568e8d3cabca4957e26b8572cc22c4814d70e69adfe9aaa4c5b38e9771b90d`. The live schema now contains that exact contract and value; transport selection and signed route guards were unchanged. The Python independent oracle was brought into line with the current prefix-token exclusion rather than the removed unbound operation field.

The isolated regression first failed on the missing value (run `20261220T121609861Z-12993-2lx0h7`), then passed 3 tests and 13 assertions (run `20261220T121714946Z-15744-m7zs50`). It checks Ajv validation, missing and duplicate token rejection, actual generic table filtering including a nested token, and neutral parser vectors against the Python oracle. The broader fleet-parser test could not load due to the separately missing funded-retirement module (run `20261220T121548007Z-11766-hcry8s`). No fleet execution or stored-generation modification was performed. The sealed generation must still be promoted after its live source closure is restored.

Blocker: `g1-m12-972`.
