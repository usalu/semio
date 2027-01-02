# Play export destination ownership

The owned Play static exporter now gives each export a private sibling scratch directory. Publication only removes an empty destination directory, then renames the verified tree into place. A destination file, symlink, or directory that gains contents prevents publication. Failure cleanup removes that invocation's scratch directory. Validation failures retain their private diagnostics and report their exact path.

The language-neutral fixture describes a late arrival, a preexisting sibling with the former scratch name, one successful concurrent writer, and an intact published tree. The new destination regression failed against the earlier exporter in run `20270101T065702459Z-58861-pte5sr`. All 31 Play static-site and owned-export tests and 185 assertions passed in `20270101T065758212Z-64824-ovrl3k`. An independent SQLite result corroborated the fixture ownership counts in `20270101T065810571Z-66024-b6vze4`.

The isolated canonical Pages staging smoke passed in `20270101T065930790Z-74187-g8svq1`. The current Energy and site-publisher source-cut check passed at App channel 29 in `20270101T065930790Z-74186-wtay8e`. Filesystem tests ran on macOS. The live native release command remained queued under host memory pressure. A fresh export and candidate browsers still depend on that build.
