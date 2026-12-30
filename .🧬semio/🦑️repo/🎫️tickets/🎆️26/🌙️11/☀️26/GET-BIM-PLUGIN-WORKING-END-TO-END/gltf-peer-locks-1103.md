# glTF peer lock comparison

Read-only peer receipt 20261227T110233612Z-59803-vp5v6e found the BIM model lock on g1-m11 at SHA-256 cecaa65bd5fac56e693b42e8e1ecd82c2829a4411981519d0283242959c918b2 with Draco package and snapshot edge. Its peer snapshot manifest SHA-256 79b318830209aab9685e64e612d5d48421778c09037e58cf33dca952132f5f77 names Draco by relative path; the live manifest uses workspace inheritance. m01 and server BIM locks SHA 33afa1529193c709bd34ec79f6f98a2cbf577077a5956450da8dc5dc2ff64c3f lacked both.

The m11 BIM lock is not a coherent replacement: receipt 20261227T110325575Z-62150-nw725w found peer lacks live runtime-ops dependency semio-framework-job-receiving and glTF model dependencies semio-framework-deflate, semio-framework-value, semio-ui-locale. It adds Draco and the snapshot edge. No lock was copied.

The 17 remaining exact live affected paths were checked against m11 (receipt 20261227T110419937Z-64406-dgfqzo): 13 have the Draco package and edge, one additional package and one changed package record relative to live, with no removed packages. This does not establish full manifest closure. Energy has neither; two paths timed out and one was unavailable. Tuples below are path, package present, edge present, removed package count, added package count, changed shared record count, SHA-256; errors are unverified.

```text
["✏️s/Cargo.lock", "error", "Command '['repo', 'fleet', 'mesh', 'call', 'g1-m11', 'read', '--json', '--input={\"paths\": [\"✏️s/Carg"]
["✏️s/🧑‍💻dev/🧩️composition/Cargo.lock", "error", "Command '['repo', 'fleet', 'mesh', 'call', 'g1-m11', 'read', '--json', '--input={\"paths\": [\"✏️s/🧑\\u2"]
["✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock", "error", "'base64'"]
["✏️s/🔌️plugins/🧱️block/Cargo.lock", true, true, 0, 1, 1, "0594ae5d2e561c7a77d31b6b954d8c2b32610568602fb5d62b85f2b9b949bb34"]
["✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/Cargo.lock", true, true, 0, 1, 1, "8af709d21c4cf2cce9b2cc7d5f59754f88d8ad438aceb619b3ce7ba3a6fe370c"]
["✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/Cargo.lock", true, true, 0, 1, 1, "df0c7a7b2d456dbf0c1c7bc71c99eb0aedc979986d79fab838dc4b7a7c3a6321"]
["✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/Cargo.lock", true, true, 0, 1, 1, "55ac19294361cc9644e9592a911f368d632a53d43844eed6fc09e07982fbb5d3"]
["✏️s/🔌️plugins/🧱️block/🏭️bridge/Cargo.lock", true, true, 0, 1, 1, "a9dcd05673f487ce2b964cc0f076316ff4835e5d9c95e0a429f56f7991e72200"]
["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/Cargo.lock", true, true, 0, 1, 1, "589488c28ec288a933c790341f99d1516c3382153b3f363ab12f1f158503d730"]
["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.lock", true, true, 0, 1, 1, "ae105700c16959777eeb8fb5a5a875ef2976ef9f6ea3474a539e0b428d54bb08"]
["✏️s/🔌️plugins/🧩️puzzle/Cargo.lock", true, true, 0, 1, 1, "52abacbdfa556fcfe7b51659658a018d9fc627c4863623f8e710a9f6d5ccf213"]
["✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/Cargo.lock", true, true, 0, 1, 1, "835bc5123dff760f75101950683d22af1c3e3a3e0b7113c671f603a16c8db5d1"]
["✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/Cargo.lock", true, true, 0, 1, 1, "8669f6e7df2284d97a7c4da2dfa5735ce41cfe7e707df51084073243a3b70e36"]
["✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock", true, true, 0, 1, 1, "3fa369f813b505a05dad2e9dc969a65cb711c2b9339612c53a7923d6c942f0a1"]
["✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock", true, true, 0, 1, 1, "1b0cbe3c280c885af24fbc46fcefeb17391d3fc4417e80ad8ef8af785616f441"]
["✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock", true, true, 0, 1, 1, "04b5b890e481779a7c38baa02bae153aaa08d0fbde8e5fec9e953f4e4138e6e1"]
["✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock", false, false, 0, 0, 0, "7270ea0d8daf78296403cb38e47642ae32bfbc9df6e64d7198485318e098ceee"]
```
