# Nested browser birth selection

The nested browser birth route previously accepted any fourth token as release and rejected valid site flags. It now delegates the complete request to `nativeBrowserSiteSelectionV1`, retaining the existing environment mode check and exact Original authority issuance. Neutral cases cover valid frozen digest with registered and repository placement, malformed and repeated digests, and existing placement and profile cases. An Ajv schema plus SQLite cardinality oracle validates the cases independently; an inherited Original test rejects a different digest or profile.

The focused suite failed before the change in 20261228T115854142Z-10188-8kf14y and passed 6 tests with 111 assertions in 20261228T115925495Z-11808-jhyh8q. The legacy birth file and browser-site route were not edited; the active cut was not restarted.
