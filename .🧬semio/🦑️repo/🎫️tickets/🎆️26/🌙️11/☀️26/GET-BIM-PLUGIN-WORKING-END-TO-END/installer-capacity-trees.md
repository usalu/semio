# Installer Capacity Trees Symbol

The 339583548858 snapshot failed E0425 in `semio-framework-capacity-run-admission`: both calls in `🎫️gate/🚪️selection/learning.rs` used `outcome::measure_trees`, which was not exported. The live file has already been corrected to call `outcome::trees` at both sites, preserving roots, deadline and cancellation. `📐️estimates/✍️outcome/🦀️.rs` reexports `footprint::trees`, whose signature takes those same three arguments.

The live file and active immutable snapshot `/Users/ueli/.lv/o/3f08/c/8b7e6ffcde6f` both have SHA-256 `4934c5592d63a2a475293c606d045f63b680480349112284145ce8d6a620ef86`. The newer installer was ongoing at inspection, so successful compilation is not established. Its capture log also reports an offline Cargo.lock refresh failure involving pin-project-lite and continues with the captured lock. No source was changed and no build was started by this check.
