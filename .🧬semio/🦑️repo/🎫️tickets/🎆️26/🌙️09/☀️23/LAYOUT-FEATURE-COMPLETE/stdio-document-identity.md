# Stdio document installation identity

Plugin discovery rejected the documents component declaration because the installation identity schema explicitly forbids generic 📄. The component now declares 📚️stdio-documents, a distinct documents identity; the previous full identity had no other authored consumers in the hub, plugin and framework trees. The package ID and source directory remain unchanged.

A regression reads the real Cargo declaration and checks it with the independent TOML parser and Ajv schema as well as the production declaration parser. It failed before the source change and passes afterward. Deployment suite: 3 tests, 140 assertions, run 20261226T213923355Z-61255-pbbvme.

Full live source registry discovery found 78 deployable rows among the 82 component manifests. The initially selected 📚 emoji collided with flow-extension-dictionary; there were no duplicate plugin IDs. The documents declaration and focused regression now use the unused 📑 identity. The real parseModuleDirectories owner accepted all 78 live rows (run 20261226T214201534Z-69800-35kd70), and the independent TOML/Ajv deployment tests passed 3 tests and 140 assertions (run 20261226T214201533Z-69799-yme41n).
