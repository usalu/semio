# Compact catalogue parity

The fresh read in `20261220T060204365Z-89967-osssdb` found the complete `--subtree` flag declaration, test-file synopsis and dry-run example in the authored catalogue. Both compact projections had `--charges` but were missing those subtree entries. The authored catalogue already contained both features, so it required no edit.

The checked-in generators rewrote the compact runtime and help projections in `20261220T060212190Z-90286-1afkld` and `20261220T060212298Z-90287-9n58ui`. A separate parse confirmed both features in all three documents, including their command flags, synopses and the subtree example, in `20261220T060221907Z-90720-b4eyms`.

Both parity suites passed in `20261220T060221917Z-90719-g1cq4t`, with four tests and 509 assertions. No Cargo or installation ran.
