# Writer Bridge Locked Graph

The Writer bridge lock lacked two direct local dependency edges present in the current package manifests: `semio-plugin-instance-natural-publication` → `semio-plugin-document-media` and `semio-plugin-retained-command-operation` → `semio-framework-diagnostic`. Both target package entries already existed. Added only those two edges to `✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock`; Python TOML parsing and unique-edge checks passed in run `20261220T190357509Z-44203-l770i1`. No third-party versions or other rows were changed.

Full locked metadata remains unverified: the managed Cargo route waited for scarce capacity and was cancelled (`20261220T190313332Z-42104-1itfpv`); a light raw metadata attempt was refused by the authenticated compiler ingress (`20261220T190326718Z-42729-7676lg`). Other graph drift is possible. The coordinated managed check should be retried.

Pending command: `repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --manifest-path ✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.toml --format-version 1`. It was cooperatively cancelled while waiting for capacity; no Cargo child ran.

A subsequent unique-manifest audit identified the missing `semio-os-channel` → `semio-os-channel-projection` path edge. The projection package was absent from the Writer lock; its unique manifest declares version `0.1.0`, no normal dependencies, and a valid library path. Added exactly that local package and edge; parsed TOML and unique-edge checks passed in `20261220T191307252Z-70017-ki5xkt`. Its dev-only serde_json was not added to this non-member dependency package. Full locked metadata is still pending.

## Scoped resolver and final verification

The managed offline resolver `repo cargo --store=shared --configuration=prototype -- update -p semio-writer-mutation-bridge --offline --manifest-path ✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.toml` succeeded in run `20261220T193444960Z-23748-ezdwsp`. Against the saved exact baseline, it removed `semio-framework-diagnostic` from retained-command-operation and sorted two adjacent dependencies. The diagnostic is actually dev-only in its live manifest and this package is not a Writer workspace member; the earlier report incorrectly described that edge as a direct runtime dependency. No registry package name, version, source or checksum changed. The other previously recorded channel and natural-publication edges remain.

Full locked online metadata passed `20261220T194313144Z-57785-xfuvzd`, fetching already-locked archives; full locked offline metadata then passed `20261220T194423132Z-64514-dbkwb2`. Final lock SHA-256 `ddcbfd9d474a2d016e22c7afa72c621bc30776025de2c4ce0f0f621f4e08b835`. No compilation ran.
