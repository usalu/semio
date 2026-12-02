# Page Operations Navigation

The fresh acceptance report recorded four additional English/German failures: the page-two marker was not visible before save or after reopen, while the independent PDF readers confirmed both saved files contained the marker, red rectangle, A4 page and 90-degree rotation. The text layer displays only the current page; both operations were performed while page one remained current.

The journey now invokes the existing `go-to-page` command for page two after inserting the page and again after reopening. Each navigation must show the exact page-two text-layer heading before the corresponding visible marker assertion; the original saved-file oracle and the title, page-count, rotation and rectangle checks remain. Bun accepted the TypeScript syntax. A coordinated en/de browser rerun remains necessary; no browser or Cargo was launched for this change.
