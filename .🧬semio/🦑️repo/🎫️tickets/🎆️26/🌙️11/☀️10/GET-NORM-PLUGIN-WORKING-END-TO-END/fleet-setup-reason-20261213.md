# Fleet setup missing-output classification

The setup staging path throws the structured `caching.bootstrap.missing` refusal. Matching its machine-form `message` as English prose incorrectly classified missing build output as non-relocatable. Setup now recognizes the structured error and exact catalog key; other errors retain their prior classification. The existing schema-owned reason text remains unchanged.

The pre-fix focused Bun run `20261213T200155065Z-84478-33c66e` reproduced the failure. The post-fix full setup test run `20261213T200229209Z-85335-6ii105` passed 12 tests and 225 assertions, including missing output under English and German environment choices and the existing Python-based independent checks.
