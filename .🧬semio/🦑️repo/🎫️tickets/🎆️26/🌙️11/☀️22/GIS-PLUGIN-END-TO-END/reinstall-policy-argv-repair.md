# Reinstall policy argv repair

The native startup path called `text("argvEnvironment")`, but the embedded reinstall policy omitted that key, so every invocation panicked before dispatch. The policy now declares `SEMIO_REPO_ARGV`, matching the host-capacity TypeScript re-execution protocol.

A language-neutral fixture lists every native `text` and `number` policy key. A Rust test exercises each accessor, while the independent Ajv test validates the policy, rejects each omitted key, and compares the fixture with literal accesses in both native source files. The focused Ajv test passed (1 test, 40 assertions); the existing protocol parity suite passed (4 tests, 12 assertions). The added Rust test and rebuilt native dispatch probe still require execution through the coordinated installation.
