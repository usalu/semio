# Canvas Click Travel

Document gestures retain their press origin and a sticky movement flag. A primary release is eligible for a click only when its matching press stayed within four logical pixels on each axis, including its release position. A drag clears any prior click, while a genuine pair still dispatches one double-click. Movement and release state changes remain inside the action batch publication callback.

The language-neutral cases cover stationary and near clicks, endpoint drags, excursions back to the origin, and movement observed only on release. The pinned Node check reads the Rust helper and publication sites, evaluates those cases, checks click pairing, and generates a Rust test harness. The check passed. The installed Rust compiler matching rust-toolchain.toml compiled and ran the extracted actual-source helper against all five cases successfully. The full renderer build was not run.
