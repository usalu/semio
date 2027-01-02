# App child receipt custody, 14:27

The current `📜️declaration/🧩️app/🦀️.rs` SHA256 is `15e588b5ca28dd3cd5935f4ad7f5524bc2c60906ddad83e120d13b6c64f69b88`; line 13 mounts `🧾️child-receipt/🦀️.rs`, absent locally. Bounded journal scan `20270101T142723572Z-94823-ufatdx` found this parent published by g1-m01 in set `1798809643968-000000-g1-m01` but no published child put.

Authenticated g1-m01 live worktree read `20270101T142728797Z-95354-0ibudg` returned child 485 bytes SHA256 `883b6719d94b48ee332474075e8bb22f101cf8b944a75862e989bfa85648979e` and the parent. Independent base64 digest `20270101T142736220Z-96015-r8nllz` confirms both peer hashes and exact local-parent equality. The peer read log contains the source bytes. This is authenticated same-parent worktree custody, not an advertised child journal record. No source was changed.
