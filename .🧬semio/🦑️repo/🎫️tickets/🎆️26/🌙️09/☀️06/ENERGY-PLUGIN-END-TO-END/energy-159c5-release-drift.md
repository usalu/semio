# Energy release drift from 159c5

The coordinator's `20261230T025723843Z-84695-yvo6ps` compared 3,158 Energy source/schema paths to immutable `/Users/ueli/.l/3f08/c/159c5b290851` and reported 91 changes at that moment. Counts include test fixtures and dependency manifests, so they are not 91 distinct shipped features. Concurrent shared work continued after that reading. The specific release-critical source traces below were independently checked; they do not prove the full live tree compiles or that the active guest actually consumed every cited file.

## Portable EPW: exact-cut compile risk

In 159c5, `🧵️simulation-session/🦀️.rs:435–437` mounts `weather` and re-exports `weather::portable`; the captured `🌦️weather/🦀️.rs` does not declare `mod portable`. The captured `🧵️run-job/🦀️.rs:181,280` also names `super::weather::portable::PortableWeather`. The portable source itself is present, but unreachable without the module mount. Live adds the mount at weather line 21. The same captured portable source calls `semio_s_plugin_energy_epw::weather_record_fields` at line 31, while captured `🧩️extensions/🌦️epw/🦀️.rs` has no such function; live adds it. A native compile of those exact captured files must resolve neither reference. Check the actual guest receipt and retained report rather than treating an eventual older artifact as current.

The new EPW function removes an owned intermediate and reads 35 standard wire-order fields. `energy-cut-epw-air-check.py` verifies all 15 consumed indices against the existing stdio `EpwRecord::fields()` order and the cut/live mount gap (`20261230T030027700Z-26110-obgxbi`). This is static mapping evidence, not execution of weather parsing or annual simulation. The unchanged captured run-job and portable source mean the fix needs the mount and EPW implementation together; copying only one remains broken.

## Authored central air and exchange

Live mutation owners refuse deletion of a loop/setpoint manager referenced by a central-air design and refuse changing loop terminal membership or design flow while a design depends on it. The cut lacks these guards. Live model validation also checks terminal-zone cardinality and adds retained/DSL/native derives and exact-bit equality; the air-loop engine change seen here updates coverage/approximation notices, not the numerical loop. Releasing the cut would miss these authoring protections and may allow dangling or inconsistent designs. Its new `🌬️air-system-design/.../✅️native-validation` file is a duplicate of the already-mounted `🎛️air-system-design/.../✅️native-validation` SHA `3645f934d465bbca`; the existing mounted version is already present in the cut. Do not count the duplicate as a new mounted capability.

Live epJSON exporter adds a design-only unsupported diagnostic; both live and cut retain the central-air hard refusal. No live `write_cav` or central-air epJSON raw graph import was found: the native reverse export and graph import described in `central-air-export-live-readiness.md` and `central-air-native-readiness.md` remain detached and uncompiled. A fresh capture alone does not deliver them.

## Protocol and locks

Live snapshot Protobuf adds `portable_weather = 8`, GraphQL adds `portableWeather`, and diff representations add the corresponding optional field; GraphQL diff model is now nullable. These are source-shape observations, not proof of codec interoperability or field-presence semantics. Live `model/Cargo.toml` adds the editor file-transfer workspace member/dependency and its lockfile contains that package with export/session dependencies, consistent at the named-edge level. The bridge and model lockfiles have other dependency changes. The lightweight check does not resolve Cargo or prove `--locked` across the workspace.

## Recommendation

Keep the active immutable run as diagnostic evidence only. Once the coordinated live owners, manifests and locks are stable, capture a new immutable candidate and run source-admission, locked dependency validation, native focused tests (EPW vectors, pinned portable weather, air design and mutation guards, epJSON/IDF refusal), the full managed component build and strict browser acceptance against that exact output. Do not publish 159c5 merely because its older build produces an artifact. Also recapture or regenerate the detached reverse-export patch before applying it: the live file-transfer owner was split after the draft and is no longer the same source shape. No Cargo, browser or product mutation was performed for this audit.
