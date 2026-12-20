# Scheduler Source Pin Preflight

The failed cut `e8e8bec4f70e` lists both `🔌️delivery/🦀️.rs` and nonexistent `📨️delivery/🦀️.rs` in scheduler ProcessOwnerInputs, while the owned-growth module declares the former. Live schema has since removed the dangling mail path and retains the actual module. All nine live declared input paths exist. g1-m04 and g1-m18 match the live schema, owned-growth root and delivery source; their mail path is absent.

The live `schedulerSourceDigestV1` completed read-only and returned `5975f1bb65d1a1ecf25d531fea00d5884e80b1bd40ce3a55a47199674366fd02` (`20261220T150025619Z-77599-0yiapb`). No source was changed, and a fresh source capture remains necessary.

The existing scheduler test could not load because its test-only `🧪️tests/receipt-misses.json` is absent (`20261220T150035894Z-77690-evu58h`). No production build or test verdict is inferred from the successful digest.

## Receipt diagnostic reconciliation

The scheduler had three conflicting receipt inspection and diagnostic exports. The peer implementation and live MissProgress schema agree on eight structured reasons; the fixture distinguishes missing files from malformed or unreadable receipts. Reconciled the structured implementation with the live explicit required scheduler name check while retaining identity, source location and digest, physical executable stamps, and per-executable source self-proof. The diagnostic remains schema-validated and contains no receipt content.

The restored receipt-misses.json fixture matches g1-m18 SHA-256 afdebd64c02e5a59c44547b7afc52b8bb03d9a8309c82f228eec2ecf960481d8. Added a regression for a valid receipt without the named scheduler. Focused suite: 15 passed, 74 assertions, run 20261220T150523524Z-85457-8zf1sl. Component driver direct import passed, run 20261220T150509218Z-85048-deut82. No build was started.
