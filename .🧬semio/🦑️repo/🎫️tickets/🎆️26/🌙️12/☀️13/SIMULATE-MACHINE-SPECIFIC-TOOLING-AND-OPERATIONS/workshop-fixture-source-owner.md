# Workshop Fixture Source Ownership

The existing Process3D test harness now embeds 24 canonical neutral fixture files, exposed as constants to 25 existing workshop-law call sites. Every constant resolves to the same original file as its replaced include; the duplicate counterbore call sites share one constant. Tests still use compile-time bytes and do not read runtime paths. The harness is already a dependency of both workshop test targets.

Pinned rustfmt parsed both changed files. The repository native source analyzer reports workshop laws 292,063 → 192,355 bytes and harness 30,001 → 132,924 bytes. A separate staged CNC mounted law and its exact neutral fixture project the workshop target at 202,357 bytes. All are below the 262,144-byte admission limit. Native compilation was not launched.
