# Owned Growth Delivery Schema Recovery

The native source census found the Rust `include_str!` target missing. Peers g1-m02 and g1-m21 agreed byte for byte; the restored schema has SHA-256 `682b0f9f2e6ec2d1d80be8f097d43cd5147fcc551c7beb3969c00b406d4147b3`. Its argument, marker, 192-byte bound and 5000 ms deadline agree with the live Rust delivery owner. The Rust admission owner reads the schema argument directly.

Focused Ajv run `20261220T164117782Z-12108-he5yr7` accepted a valid selection and rejected zero PID, invalid digest and extra fields. Native compilation remains for the foreground retry.

## Delivery Test Fixtures

Restored the seven frame vectors from g1-m02 (SHA-256 `eb15ceb5df3b618a58349ceaf1f2d696da3fd39d5082c845320f27c2452016a9`) and the fourteen named vectors from g1-m21 (SHA-256 `5cdcf5085751fd95f768fc41aef3c13f7ea0f479554f48fb2a9432744543f5eb`). Each other peer lacked the respective fixture, but both peers match the live Rust frame decoder and named-vector consumer byte for byte. Independent Python frame checks passed all seven and verified the other fixture shape in run `20261220T164258004Z-14859-n095da`. Rust tests await governed compilation.
