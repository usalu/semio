# Guest source admission preflight

Run `20261229T144632856Z-96932-b5ikt1` stopped guest source admission at unit 567 of 968: `semio-plugin-instance-app` 265,411 bytes against 262,144. Frozen earlier warnings included `semio-plugin-decl-app` 260,974 (1,170 spare), `semio-os-store-engine` 259,285 (2,859 spare), `semio-os-store-document` 259,164 (2,980 spare), and `semio-plugin-decl-surface` 257,466 (4,678 spare). Later units were not admitted and these values do not establish current live sizes.

`repo limits` supports selected owner/structural checks, but its documented contract does not establish exact whole-WASI closure admission. No supported admission-only closure CLI was identified in this brief inspection. No native build or source modification was performed.
