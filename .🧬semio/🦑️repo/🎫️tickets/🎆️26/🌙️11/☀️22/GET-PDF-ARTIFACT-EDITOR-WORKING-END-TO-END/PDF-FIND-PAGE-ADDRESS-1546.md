# Find replacement page address

Replace Hit now requires the command's declared one-based page and the stored object's zero-based page to agree. The action and the structured replay both perform the check before resolving or changing a text run. Missing, malformed and overflowing page addresses fail with a localized notice. The prior route used the object's page even when the action identified a different page.

The Rust regression contains identical text on two pages. It admits a matching page and checks the emitted page-content mutation, refuses both cross-page combinations, and refuses replay without a declared page. The source regression failed before the change and passed after it. Pinned Rust accepted the action and fixture syntax and type-checked the extracted exact page guard. Both independent readers agreed on the four matching and mismatched reference cases. Their fixture does not exercise the product. [Independent reader controls](FIND-ADDRESS-ORACLE.md)

This check covers contradictory page addresses. It does not bind a gesture to its previous committed frame when the same object slot changes or an app window is retired. Native and browser qualification remain pending. [Direct owner trace](PDF-FIND-DIRECT-OWNER-ROUTER.md)
