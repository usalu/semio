# Browser pack Vite custody

The native browser-pack entry now borrows the canonical release Vite artifact for owner `os-dev:<variant>:react` through `withViteArtifactV1`, verifies the supplied source is that admitted artifact, stages while the reader and product image remain held, and rechecks the artifact around staging. The Cargo registry hold ends before the Vite artifact is borrowed. The artifact reader itself validates the receipt and rechecks again during settlement.

The scoped staging tests pass (2 tests, 5 assertions), covering refusal of another source, the staging sequence, and failure on a changed artifact. The existing private-repository Vite reader tests were also attempted but both exceeded their approximately 10-second fixture resource loan during source admission on the busy machine; they did not reach their intended assertions. No release pack was started after the source-custody issue was identified. The earlier ordinary Draw Vite cut was found to lack writable local storage, so a corrected cut must be used for the real pack.

## Corrected Draw preview

The ordinary release Vite artifact was refreshed with browser-local storage and referenced assets. The native browser-pack command completed successfully under the Cargo registry reader and the receipted Vite artifact reader. Its candidate is `🗑️generated/p`, kind preview, manifest version `ef6e014ce18309b27ecdea8d745e50d77439267eaf6ad9225b580ac3582b452f`, entry `assets/entry-Bq4v3iIS.js`, and 173 manifest files. The source artifact rechecks passed. Runtime browser acceptance is being handled separately.

## Refreshed preview p2

The refreshed ordinary Vite output was packed under the Cargo registry and Vite receipt readers into the distinct ticket-generated p2 candidate. The preview has 174 manifest files, version `7339dfaea0f67496113739078d41087aac667412a747aa4812843603697e5c56`, entry `assets/entry-BdL_0heB.js`; its packed manifest is listed as an offline start file. The prior candidate remains untouched.
