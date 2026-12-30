# glTF package data URI error mapping

The held `2124db71c60f` Wasip2 compiler reported E0599 at the scene-assembly package image URI conversion: `ok_or_else` was called on `Result<String, ValueError>`. The live provider retains that return type; the earlier held `4b38ae86e934` caller used `map_err(|_| too_large(&path))?`. The live caller was restored to that exact expression, retaining the package-specific path finding and existing fixtures.

A ticket static regression failed before the change and passed afterwards (`20261228T184630388Z-11549-wt48q4`), checking the provider signature and consumer mapping. This is a structural check; no Rust compile was run after the change. A fresh managed capture and build remain required.
