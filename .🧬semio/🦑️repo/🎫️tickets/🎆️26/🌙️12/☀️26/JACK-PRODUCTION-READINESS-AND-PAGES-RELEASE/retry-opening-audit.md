# Retry opening-retirement custody

`retry-native-delivery.ts` binds the unique opening release link to the authenticated descriptor child and checks the parent record and log digests. It verifies the real opening-retirement landing before selecting either retry branch, repeats that verification while checking each completed or failed attempt, and requires completed handoff link and evidence to match. The existing failed evidence, exclusive reservation, second failed evidence check, fresh build, promotion, and Pages verification ordering remains intact.

The opening proof contains the core baseline at its own snapshot digest; it is not equal to a separate core proof evaluated at the later descriptor snapshot. The opening verifier itself checks both the core baseline and the opening publication rows at the descriptor snapshot.

Managed focused run `20261229T180445097Z-39415-vlwqt4` passed 47 tests across site retry, release links, and opening consumer. These include SQLite-backed neutral retry cases, rejected opening and descriptor drift cases, and a completed-branch denial ordering law; the latter exercises retry orchestration with a failing callback, not a native end-to-end release. Run `20261229T180503428Z-40199-nu6xb5` accepted the retry TypeScript syntax; it is not a full typecheck. No delivery, native build, or promotion was launched.
