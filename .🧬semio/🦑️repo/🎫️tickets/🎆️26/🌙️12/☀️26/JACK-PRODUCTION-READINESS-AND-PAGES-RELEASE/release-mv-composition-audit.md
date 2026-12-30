# Release candidate base and overlap audit

Repo run `20261229T130338366Z-63892-6uf75p` checked every declared base: all match live except four mc paths below. The staged-tree scan found no staged new file already present live. Recheck at composition time; this is a point-in-time read.

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🔣️.json`: base `fa49e86995c637e3d34c0af647f7344196ad353aac18155797332f461ce48adf`, live `13704a9a06ddfc491dbc4df9f7c043b4da74b1a3824475a4c1fdd1632d05544c`, mc post `22d8f7121f3996eeeb0cdc8022b79e19ac2f9b416418f9c0edc3fc34477702f3`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📖️texts/🔣️.json`: base `3571981568861ee6ca72667a026885c86c0f9e195257545d90a4a6a4ef17124b`, live `898b0f2a31e02384b44adea7f5f69b40fa1ac123dec2cf3191f24f0a0664b1fb`, mc post `ef739a9bfc5cb2b4cb719bd030cff771a40ecfd154ead13b6958925f8459085c`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧪️tests/🔣️.json`: base `1f6b3dbb21ae973706d9fa3973e06e067dd41689c3033c72a57516ec35ac22ed`, live `ccfcca8c06ab2ada18639f94385d26f8db853cdead10b43593de6aafba833f34`, mc post `ccfcca8c06ab2ada18639f94385d26f8db853cdead10b43593de6aafba833f34`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧪️tests/🟦️.test.ts`: base `24deb1f98f19bf8dd2b94b0b5754744e85c7898be281e27b177be0f952d343d7`, live `1fa3086121b50863e79889ce109992a2e563de78a2c590e4bc7a8104cb17c808`, mc post `32bc91cc4a4cb2fa7fbf922c3bc23a826e7f221f9f7bdcea48998a37efb47beb`.

The registry post and live parse to identical JSON; only formatting differs. The nine site messages are present live with different wording, but all placeholders agree in both languages. The browser fixture live bytes equal mc; the live browser test covers its nine fixture vectors and adds four dependency-metadata assertions. No mc vector is lost. SQLite independently compared the 18 language/placeholder sets and fixture option extraction matched for nine cases in run `20261229T130533593Z-80429-kdd3dp`. The existing browser SQLite oracle independently checks variant/refusal, but placement/source expected values are derived from argv.

## Overlapping staged paths

- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts`
  - lv: base `81a62144bb8e9964c6820632fd027b8833dc19367454e6844c16c5616343e6b5`, post `47a0ce6fba3b8922fda6ed043fdddd962eb0a00e49eed70d8a6ed4b7be699ae0`
  - mf: base `81a62144bb8e9964c6820632fd027b8833dc19367454e6844c16c5616343e6b5`, post `f8f1d443b8e6488e690e56a7ae3b17e3a6c28370e75f7b44a8d514804fa898d2`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧪️tests/local-site.test.ts`
  - lv: base `eba9e5b63c3a82536ee0e54b89f147c4c7066cd62de65f98efe7ef850f41058f`, post `3df9ca23f110bb1a3f5e66da2a670a1aff5be811a195ed1f441434b0d4fb7fc9`
  - mc: base `eba9e5b63c3a82536ee0e54b89f147c4c7066cd62de65f98efe7ef850f41058f`, post `43ffd2bb2de9cf22ee9711080078677cae7c1133a4138d2fd8dc3c9332a850fe`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🟦️.ts`
  - lv: base `4e075c59a35b7fd8b74bda5093657f6f6187a5d81bab301d5ae846284b04e090`, post `78c72b36a39afc09c5ed38247ad3e6b9a1beb7bc2ea361b222fb65b283a550d2`
  - mf: base `4e075c59a35b7fd8b74bda5093657f6f6187a5d81bab301d5ae846284b04e090`, post `00b5cbb26f32bfb980f7b9cad8ff4dfe2890b03469df089a8eaba19dee8f3fe9`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🟦️.ts`
  - lv: base `4241df3feccea2134c17b0c2938fa1c2e3f2de4eb78f57df33c8da3418791592`, post `1506dedbd8cadb59e44a6abf7ffa303145bb55469c12ca7f949bbea3648745a8`
  - mf: base `4241df3feccea2134c17b0c2938fa1c2e3f2de4eb78f57df33c8da3418791592`, post `9956ba0e0173e0f07bf11d0c597fddf50794acfc49d57b1f21f8c8e0a2390c49`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts`
  - lz: base `02183d1c07815d4a5eeec8022fff6d8232c34b14cc55d1c5831ecb9b50afea2f`, post `0565fb3ba6b125c2bb0a23604239c46b743b7d771746c286de25ce93eb145f24`
  - mc: base `02183d1c07815d4a5eeec8022fff6d8232c34b14cc55d1c5831ecb9b50afea2f`, post `70f40f8e4594bbca5a36b54028234d8445399ab06fae59ab8b0d40768414e838`
  - mf: base `02183d1c07815d4a5eeec8022fff6d8232c34b14cc55d1c5831ecb9b50afea2f`, post `d91b67369193ce58d247dc425d05ab205c92cc28918aea91627614802d20fc68`

## Reconciled mc stage

`🗑️generated/mv` contains the exact four accepted mc writes and one deletion, with the four already-live paths omitted. The receipt `🗑️generated/mv-receipt.json` pins all omitted live files, retained output hashes, and bases. The approved cross-stage overlaps remain unchanged. The staged inputs and pins passed Repo run `20261229T130548737Z-82897-o0p5mf`: manifest SHA-256 `4c56b851cffd05692b77c917301bda76c383a7baa647114f104e16152e0934b6`, receipt `48bff8c5962d93fd4ef206e344099b2783246fbc99e4465c44948f60d6e7a4c9`. Recheck every receipt pin before composing. This preflight does not assert a compiler or full suite result.
