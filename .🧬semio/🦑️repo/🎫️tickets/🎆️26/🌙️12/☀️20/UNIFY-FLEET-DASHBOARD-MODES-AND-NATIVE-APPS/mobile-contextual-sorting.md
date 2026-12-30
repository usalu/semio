# Native Contextual Actions And Sorting

The iOS and Android machine lists expose sorting and row-level navigation or filtering. Machine detail sections offer account ordering and provider filters, inventory ordering, process ordering with existing confirmation for destructive actions, and event ordering and filtering. Menus are localized in English and German. Android polling defers UI replacement while a menu is open.

Both clients decode optional private contact information only for signed-in accounts in live responses. Historical decoding discards the field, and menus do not copy it. The model contract checks use a transient generated marker without live data.

The iOS simulator app built for arm64 and x86_64 in `native-sort`, and the standalone Swift contract passed. Android native compilation and the JVM contract are unverified because this host has no configured Java runtime or retained Android SDK. No live app or simulator was launched and no screenshots were captured.
