# Durable Funded Compiler Receipt Custody

The persistent Native creator now writes the verified stage digest and file stamp into `image.json` with the original child allocation, parent identity, policy, charge and staged backing. It writes and syncs the receipt and directory under the original sibling writer before reader handoff. The alternate import receipt writer cannot introduce this evidence.

Restart reads require the exact bounded sidecar and backing when the binding is present. Ordinary images with neither a binding nor the sidecar remain valid. Missing, changed, rewritten or unbound staged receipt files fail closed. Mount observation can see backing block usage change within the physical ceiling while preserving the original staged amount in the bound receipt.

Recovered retirement compares the durable evidence with the actual committed parent allocation obtained through the enrolled cleanup token and checks the recovered sibling writer before detach. It also checks the unchanged Native image receipt, exact staged file and inactive directory inventory immediately before removal. A coherent foreign receipt and marker still have no authority over the journal. Failed revalidation preserves the charged allocation. A crash before a complete Native image receipt or partway through deleting the staged sidecar leaves the charge held when the original evidence cannot be re-established.

The compiler-specific caller must return its authenticated detached receipt observation to the stage callback. Mounted compiler verification and verified compiler placement publication remain separate work inside the persistent writer boundary. No compiler-facing module changed in this slice.

Six focused tests passed with 125 assertions in `20261217T093944822Z-38415-85ca2l`. Restart cases use inert temporary files plus an independent SQLite decision. The command import passed in `20261217T093918761Z-37963-rrg4u9`. No real image operation or release ran.

```sh
SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/🗑️generated" repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts' --test-name-pattern 'recovers a durable staged receipt|verifies funded staged receipt ownership|stages the original funded sibling|orders the actual funded transaction|traces original request|requires actual entered physical completion'
```
