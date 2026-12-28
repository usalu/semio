# Wire ingress source recovery

The live `📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs` names missing `incremental_page` and `bound_incremental_page` by explicit paths (`20261227T095804170Z-11321-zvfi9z`). Authenticated g1-m10 and g1-m20 returned identical bytes for both (`20261227T095813470Z-11463-2a360p`, `20261227T095841834Z-12026-l4rsdd`). The matching peer ingress has the same incremental declaration; live additionally declares the bound module whose matching peer source exports the declared type. Both were exclusively created `20261227T095924016Z-13140-hhopfy`:

- `📄️command-page-behavior/🎟️paid/🧩️incremental/🦀️.rs`: 12,141 bytes, SHA-256 `2ad15a46f83287cded15e5ca3977aaa851203578fea1d9d459f2ed3bdde422b6`.
- Its `🔗️bound/🦀️.rs`: 3,301 bytes, SHA-256 `573b880e0e5c7f13f7ede4177315c74b6e8540f21d340d839020993fa35c35b8`.

The actual `readRustSourceClosureV1` walker revealed additional missing inputs (`20261227T095937883Z-13360-6m227n`, `20261227T100036877Z-15467-xvso2c`). Matching authenticated peer bytes were checked and exclusively created:

- `📄️command-page-behavior/🎟️paid/🦀️.rs`: 3,318 bytes, SHA-256 `a6b6c109058eed227ca6b913c1f40cb7518f8bc463071a91e141b968ade8a26f`.
- `📄️command-page-behavior/🎟️paid/🧩️incremental/🔗️bound/tests.rs`: 3,093 bytes, SHA-256 `2ebff2037b5de3be80a113e6a8eecdcb20ff76c0aa870b202769117d7f4e87de`. Both files were read from g1-m10, g1-m20 and g1-m03 (`20261227T095956753Z-14120-qivfpx`, `20261227T095956870Z-14118-o5furn`, `20261227T095956753Z-14119-f3xcmn`), and created `20261227T100022909Z-14846-xkk4yc`.
- `🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs`: 13,060 bytes, SHA-256 `92b2abbd8427e5a4aaaec29d9c76c30f6c6b92b7c6e59de063ea4cf41d637404`, from g1-m10 and g1-m20.
- `📨️envelope-and-rejection-behavior/🎟️single-batch/🦀️.rs`: 3,709 bytes, SHA-256 `7a2051d3ba8911fcd91368094005e4369609a9df3a5078994188e597230ce33f`, from g1-m10 and g1-m20.
- `🧪️tests/🧫️fixtures/🧩️incremental-page/🔣️.json`: 139 bytes, SHA-256 `b9ad4348526deba58c47091d360a2c1d1cbd3c59c6489676c2c21ccbc5fb024f`, from g1-m20 and g1-m03. These three were exclusively created `20261227T100203922Z-17533-a7giea`.

Live source closure now succeeds under default, minimal wasm32/wasi, and test cfg (`20261227T100213675Z-17751-1ysqe7`). The production observations count 17 files, 157,897 bytes and 2,389 active lines; test cfg counts 20 files, 213,837 bytes, 3,051 active lines and eight embedded fixtures. This is a lightweight source walk, not a full build, custody-backed admission or proof of the exact selected compiler cfg. No existing source was replaced.
