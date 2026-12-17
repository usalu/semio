# DIN EN 16798 Hourly Evidence Source Routing

The normal Properties draft still declared the ordinary `setField` action. The renderer only retains a Source and sends the small path/revision action when it receives the dedicated `issueHourlySource` action identity. The real DIN editor now passes the existing issuer constant into the draft declaration. The native UI contract asserts that this action is present in the rendered draft. Ordinary field and clear operations continue to use their existing actions.

Run `20261213T065027882Z-29636-s3agoc` witnessed the incorrect declaration before the repair. Under the existing raw-media policy, the action metadata for a maximum-length revision is 91 UTF-8 bytes within the 8,192-byte issuer envelope. The separate raw-media ceiling is 8,388,608 bytes. The browser fixture's full and missing-hour records use 797,415 and 797,324 bytes. Independent SQLite verified both sample counts and byte sizes in `20261213T065141177Z-31276-9q7rob`.

The transport witness uses the production renderer's capture, claim and send functions. It rejected a stale revision and a duplicate claim. Both draft payloads crossed in 195 bounded pages each with identical SHA-256 at the receiver. Cancelling after the first page emitted the cancel frame and the owner retired the captured source. Run `20261213T065332765Z-35919-dhkd6s`. [Transport witness](🧰️scripts/din16798-hourly-original-transport.ts)

This exercise verifies renderer custody and original byte transport with a local sink. The mounted DIN browser case still needs to demonstrate that the native importer refuses the 8,759-sample record without changing the document, then admits and publishes the 8,760-sample record.
