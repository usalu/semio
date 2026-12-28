# glTF IO package boundary

The WASI schema build in lane p224391 failed because the snapshot IO owner exports its implementation through a private component module. Three existing shared helpers were restricted to that component's parent, while schema and scene assembly consume them across crate boundaries. Schema's import and export modules also have an additional component nesting, so their two parent-relative calls resolved in the wrong module.

The existing implementations of `append_base64`, `try_encode_data_uri`, and `data_uri_encoded_len` are now exported from the IO owner; import and export use the established fully qualified IO facade. This also covers the existing scene-assembly package consumer of `try_encode_data_uri`.

A neutral JSON fixture covers empty, one-, two-, three-, and binary six-byte inputs. The Rust regression exercises all three owner helpers, exact data URI length, and overflow refusal. The ticket oracle validates the fixture with Ajv and independently checks base64 and byte lengths with Node Buffer.

- Red: `20261228T155422902Z-75461-v8c7yk`, missing owner export.
- Green: `20261228T155440582Z-76232-fr9muj`, five vectors and boundary checks.
- No Cargo test or release build was launched; the added Rust regression and the affected crate remain to be compiled in the next owned capture. The failing frozen cut predates the fix.

A downstream scene-assembly audit found two additional schema document readers and the snapshot bounded data URI decoder crossing the same public facades. Their owner declarations, including the decoder's error type, are public without behavioral changes. Existing fixture/schema/Buffer checks and added export checks passed in `20261228T155936917Z-87154-gav0jf`; prior visibility was confirmed before the edit in `20261228T155922198Z-86508-viljf7`. Cargo compilation remains pending the owned release.
