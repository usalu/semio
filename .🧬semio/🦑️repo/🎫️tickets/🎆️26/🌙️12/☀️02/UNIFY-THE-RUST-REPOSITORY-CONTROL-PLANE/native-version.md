# Native Version Reporting

Leading `--version` and `-V` run in Rust. The report reads the selected checkout's launcher registry, language protocol, implementation manifest, and local runtime receipt. It renders the provisioned executable path or the localized cold-runtime message. Without a paired checkout it prints the bilingual launcher and missing-checkout lines. Runtime detection uses file metadata and receipt fields.

Eight mounted Rust CLI tests and three Go launcher version tests passed, including the shared exact-output version fixture. Two direct root-selection checks cover environment precedence and nearest paired workspace markers.

The rebuilt Rust executable matched the installed Go backend's stdout, stderr, and status in six direct process scenarios. These covered English and German choices, both root environment variables, a cold runtime, a missing checkout, an invalid explicit language, and the macOS system locale. The executable also matched all ten shared ticket command vectors. Direct cross-implementation process checks ran on macOS.

The registered build-script version alias uses the localized native version renderer. English and German version flags matched the Go implementation with the native companion absent. See [version verification](verify-script-version.py).

## Global language option

A leading language selection now stays in Rust for the public version command. The preceding binary accepted `repo --version --lang=de` but sent `repo --lang=de --version` to a runtime that reported an unknown command. The public signed-off macOS candidate matches the original version output in both option orders. Independent Python argparse and eight language-neutral vectors cover opaque tails, missing language values and scripts. [Public process comparison](verify-native-owner.py)
