# Published Cargo Receipt Recovery

The missing `📥️published/🔎️receipt` owner, schema and fixture/tests were recovered byte-for-byte from fleet replica g1-m02. The owner authenticates the compiler reservation and physical published-directory ancestry while holding the artifact reader lease. The native build call now supplies both its operation control and the original reservation issuance control (`view.control`).

The active caller already supplied Rust locators and a scoped reader, but the live store receipt ignored both. The closed receipt schema and its MJS/declaration now preserve a distinct Rust store identity, admit only the declared locator grammar, record the digest under the supplied scoped reader, and verify through the same reader; missing readers and altered content fail closed. Workspace and Rust identities with the same relative path remain distinct. The missing portable corpus was recovered from g1-m02 and the existing SQLite-backed test now also checks tampered content.

Focused combined run `20261220T144055097Z-49949-gtol81`: 5 passing tests, 60 assertions. A broader run `20261220T144007913Z-49186-6owr7r` passed 19 cases but failed and timed out in the existing global release-tool recording-publisher source scan. No compiler build was started.
