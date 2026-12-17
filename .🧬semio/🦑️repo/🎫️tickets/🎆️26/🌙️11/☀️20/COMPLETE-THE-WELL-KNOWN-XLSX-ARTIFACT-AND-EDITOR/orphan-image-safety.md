# Orphan Image Safety

The macOS attachment table can retain a pre-rename image path after the image is moved to its birth directory. A missing listed path alone is insufficient to establish that the mounted image is orphaned. The sweep now recognizes a mount under the checkout cache with the shape `birth-<24 hex>/m` and treats its sibling `fixed.dmg` as a live image. The check is repeated after holder probes before either detach attempt. A language-neutral fixture covers live, absent and out-of-scope siblings; scripted-port tests cover a sibling appearing during each holder probe.

The focused `repo test-file` invocation failed before execution because repository bootstrap reported `No such file or directory (os error 2)`. No real detach or GC was run.

Managed short-state run `20261217T084138452Z-39284-qp39f3` passed all nine focused tests with 54 assertions, including the independent Python comparison. Run `20261217T084200533Z-39739-sjny8v` then used the actual host attachment table with a detach port that fails if called. It found the three relocated Rust, tooling and dependency birth images and returned zero detach candidates in dry-run mode.
