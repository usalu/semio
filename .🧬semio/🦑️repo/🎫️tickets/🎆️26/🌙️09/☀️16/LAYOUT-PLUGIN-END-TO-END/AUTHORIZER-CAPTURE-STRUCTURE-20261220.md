# Authorizer Capture Structure

Promotion refused before publication because normal fresh and memo-backed captures did not attach the directory identity and observed membership proof that the promoter requires. Fresh captures now retain their own current directory observations; a memo replay retains the same directory and observation facts only after its existing replay validation succeeds. Failure to obtain directory identities still leaves the capture without proof and promotion fails closed.

The existing `capture-structure.test.ts` was red before the repair (warm memo returned no structure; 1 pass, 1 fail) and green afterwards (2 pass, 11 assertions). It checks that a held fresh capture uses current observations rather than the older memo, independently queries observation kind with SQLite, verifies sealed-tree drift on later directory changes, and refuses an unproven missing source. No native build or promotion was started.
