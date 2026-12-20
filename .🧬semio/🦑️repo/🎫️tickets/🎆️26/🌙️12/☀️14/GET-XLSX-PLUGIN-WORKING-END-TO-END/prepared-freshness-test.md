# Prepared Activation Freshness Test

Updated `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/📸️prepared/🧪️tests/prototype-freshness.test.ts` to call the real `preparedSourceOwnerRootV1` in its held-policy owner. The fixture and independent SQLite predicate cover ordinary owner and authenticated prototype identities, and reject forged package identity and path; additional assertions reject a forged manifest, same-crate package name and directory. An AST assertion checks the activation call passes target, source and prototype and resolves the owner under `cut.sourceRoot`.

The five prepared activation test files from the previous failure passed: 8 tests, 163 assertions, run `20261220T112957540Z-73483-6ywtzw`. The earlier first invocation `20261220T112916181Z-72866-l99rs8` was rejected because Bun test operands lacked `./`; the corrected runs passed. No production code was changed.
