# Stdio composition discovery accepts a supporting codec library

The verified native command `repo dev browser-describe stdio-bim` reached owned Cargo preparation and failed on the PSD support library (`20261228T191451314Z-67315-2x62i5`). Its physical Cargo owner explicitly declares `role = "library"` and supplies neither a composition authority nor an artifact declaration. The existing family-guest regression independently reproduced the same error (`20261228T191712343Z-9656-pbrpew`).

Discovery now accepts that exact class of library. A Cargo package with an unknown or artifact role still requires its composition authority. A physically declared composition or artifact definition requires a valid authority, including when Cargo marks the crate as a library. A declaration requires its Cargo owner. Discovery retains dependency observations for all paths and for each read Cargo manifest.

The ordinary mutation landed in `20261228T191802952Z-25319-yqqmus`. The source digest is `5cceffb2d735edb4d973ce87dd3f51e7bb592ff5701997e49336eab8d6b3a441`. Eight portable discovery vectors round-trip their Cargo metadata through the independent @iarna/toml parser. The focused run passed 9 tests and 38 assertions (`20261228T191807877Z-27093-mndd07`), and the combined preparation, ownership and output-custody run passed 18 tests and 360 assertions (`20261228T191844916Z-38087-qdqdqo`). An earlier combined invocation supplied a relative artifact path and failed the pre-existing output custody test key comparison. Re-running with the canonical absolute path passed without a code change.

The scoped descriptor retry is `20261228T191822365Z-31203-xfpn4u`. At the latest sample it was queued for its 768 MB reservation. The earlier 1,800 MB native Name control `20261228T190319967Z-61894-5lguoz` waited over 14 minutes without admission. It was canceled before Cargo started so the smaller release-critical descriptor could proceed. The captured current fixture had stable inputs and zero executed Name tests.

[Discovery audit](./native-stdio-composition-library-admission-audit.md)
