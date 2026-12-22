# 🩹 First Errors of `semio-framework-repo-cli-resident-client` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m02 at 2026-12-21T17:33:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-fleet-tls -p semio-framework-repo-fleet-identity -p semio-framework-repo-remote-execution-status -p semio-framework-repo-fleet-output -p semio-framework-repo-fleet-readiness -p semio-framework-repo-capacity-command -p semio-framework-repo-disk-admission -p semio-repo-build-profile -p semio-framework-repo-sealed-status -p semio-framework-repo-consent-door -p semio-framework-repo-cli-resident-client -p semio-framework-repo-resident-drain -p semio-framework-repo-claim-command -p semio-framework-repo-build-reporting -p semio-framework-repo-bench-comparison -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-cli-leases-command -p semio-framework-repo-test-file-plan -p semio-framework-repo-test-file-contract -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-typecheck-planner`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:33)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:33:17
   |
33 |     let reply = read_reply(BufReader::with_capacity(2, input.as_slice()), cutoff(), &interrupt).unwrap().unwrap();
   |                 ^^^^^^^^^^--------------------------------------------------------------------- argument #4 of type `StatusReply` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🦀️.rs:37:15
   |
37 | pub(super) fn read_reply(mut reader: impl BufRead, deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<O...
   |               ^^^^^^^^^^                                                                     ----------------------
help: provide the argument
   |
33 |     let reply = read_reply(BufReader::with_capacity(2, input.as_slice()), cutoff(), &interrupt, /* StatusReply */).unwrap().unwrap();
   |                                                                                               +++++++++++++++++++
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:36)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:36:13
   |
36 |     assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt).unwrap().is_none());
   |             ^^^^^^^^^^-------------------------------------------------------- argument #4 of type `StatusReply` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🦀️.rs:37:15
   |
37 | pub(super) fn read_reply(mut reader: impl BufRead, deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<O...
   |               ^^^^^^^^^^                                                                     ----------------------
help: provide the argument
   |
36 |     assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt, /* StatusReply */).unwrap().is_none());
   |                                                                              +++++++++++++++++++
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:38)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:38:13
   |
38 |     assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt).unwrap().is_none());
   |             ^^^^^^^^^^-------------------------------------------------------- argument #4 of type `StatusReply` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🦀️.rs:37:15
   |
37 | pub(super) fn read_reply(mut reader: impl BufRead, deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<O...
   |               ^^^^^^^^^^                                                                     ----------------------
help: provide the argument
   |
38 |     assert!(read_reply(BufReader::new(input.as_slice()), cutoff(), &interrupt, /* StatusReply */).unwrap().is_none());
   |                                                                              +++++++++++++++++++
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:39)

```text
error[E0061]: this function takes 4 arguments but 3 arguments were supplied
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/../../🧪️tests/🩺️status-native/🦀️.rs:39:16
   |
39 |     assert_eq!(read_reply(BufReader::new(b"".as_slice()), Instant::now(), &interrupt).unwrap_err().kind(), io::ErrorKind::TimedOut);
   |                ^^^^^^^^^^------------------------------------------------------------ argument #4 of type `StatusReply` is missing
   |
note: function defined here
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🚪️client/🩺️status/🦀️.rs:37:15
   |
37 | pub(super) fn read_reply(mut reader: impl BufRead, deadline: Instant, interrupt: &Interrupt, selection: StatusReply) -> io::Result<O...
   |               ^^^^^^^^^^                                                                     ----------------------
help: provide the argument
   |
39 |     assert_eq!(read_reply(BufReader::new(b"".as_slice()), Instant::now(), &interrupt, /* StatusReply */).unwrap_err().kind(), io::ErrorKind::TimedOut);
   |                                                                                     +++++++++++++++++++
```
