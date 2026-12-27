# Compiler restart-hold recovery

The wasm-bindgen provisioning and Block descriptor attempts failed because the compiler rebirth owner imported the absent `restart-holds.ts`. The authored file was found on fleet peers g1-m18 and g1-m20 with identical SHA-256 `510c2865228cfd6eed20941d8b4c16c93d0172434aa839d5257eaf248bc4f41f`. It was absent locally and restored with exclusive create; its post-write hash matched. Its two direct imports existed, and a static relative import walk reached 744 files with no missing paths.

The same peers supplied matching authored test, fixture and schema. These were restored only at absent paths after digest checks. The focused test passed: 2 tests and 12 assertions, run `20261227T011716688Z-59395-y2d5p9`. No heavy build was run.

Restored paths: `🔄️rebirth/restart-holds.ts`, `🔄️rebirth/🧪️tests/restart-holds.test.ts`, `🔄️rebirth/🧪️tests/restart-holds.json`, and `🔄️rebirth/🧪️tests/restart-holds.schema.json`. The verification receipt is `20261227T011716688Z-59395-y2d5p9`.
