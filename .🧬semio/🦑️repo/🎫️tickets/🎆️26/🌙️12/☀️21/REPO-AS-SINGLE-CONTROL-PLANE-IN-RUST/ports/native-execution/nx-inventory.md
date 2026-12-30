# 📦️ Nx inventory (ticket T, ports/native-execution)

Read-only inventory, 23 Dec. Nothing was changed except this file and `nx-only.py` in this folder. No Bun, Nx, network or git writes were run. Script: `nx-only.py` (reachability on `bun.lock`). The lock diff was taken from `lock-imports.py` against the accepted lock `s9b/bun.lock.accepted`.

## 1. Packages that exist only for Nx

Manifests (plain file:line):
- Root `package.json:277` `"nx": "23.2.0"` in `devDependencies`.
- Root `package.json:423` `patchedDependencies` entry `nx@23.2.0` (patch file `🩹️patches/nx@23.2.0.patch`). Remove with the root dependency.
- Tools member `🚀️bootstrap/🛠️tools/package.json:51-53`: `nx` 23.2.0, `@nx/js` 23.2.0, `@nxlv/python` 23.0.2. Keep `semio.toolPatches` (`:58`), it patches the managed copy.
- No other tracked `package.json` lists `nx`, `@nx/*` or `@nxlv/*` as a dependency. No `trustedDependencies`, `overrides` or scripts mention Nx.
- Not Nx, keep: `@semio-tech/nx-bootstrap-tools` (workspace package, used by `✏️s/package.json:356` and the repo-lib `package.json:314`), the `./build/nx-plugin` and `./storage/enforcement/nx` exports of the typescript package, folder names containing `nx`, `.nxignore`.
- Nx-only config read by Nx, not a dependency: `"nx": {` blocks at `🎓️teaching/🏐️volleyball/🌐️site/📦️packages/🟦️typescript/package.json:49`, `🎓️teaching/🏛️architecture/📚️course/📦️packages/🟦️typescript/package.json:60`, `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/package.json:49`.

Bun lock (`bun.lock`, lockfileVersion 1):
- Total keys 1786. Keys reachable only through Nx seeds: 265 (191 top-level names plus 74 nested copies such as `@nxlv/python/glob`). Remaining: 1521 keys, of which 134 are workspace links and 1387 are installable packages.
- Top level: 1470 names become 1279 (lock-imports, accepted lock). No top-level name is added or changes version.
- Root `patchedDependencies` line 1931 (`nx@23.2.0`) also goes.
- Kept although reachable from Nx: `typescript`, `tree-sitter-wasms`, `web-tree-sitter` (the tools member also needs `tree-sitter-wasms`), `diff`/`tmp` overrides.

The 265 removable keys (`key` and `name@version`):
- @babel/helper-annotate-as-pure@7.29.7 (`  @babel/helper-annotate-as-pure`)
- @babel/helper-create-class-features-plugin@7.29.7 (`  @babel/helper-create-class-features-plugin`)
- semver@6.3.1 (`  @babel/helper-create-class-features-plugin/semver`)
- @babel/helper-create-regexp-features-plugin@7.29.10 (`  @babel/helper-create-regexp-features-plugin`)
- regexpu-core@6.5.3 (`  @babel/helper-create-regexp-features-plugin/regexpu-core`)
- semver@6.3.1 (`  @babel/helper-create-regexp-features-plugin/semver`)
- @babel/helper-define-polyfill-provider@0.6.8 (`  @babel/helper-define-polyfill-provider`)
- @babel/helper-member-expression-to-functions@7.29.7 (`  @babel/helper-member-expression-to-functions`)
- @babel/helper-optimise-call-expression@7.29.7 (`  @babel/helper-optimise-call-expression`)
- @babel/helper-remap-async-to-generator@7.29.7 (`  @babel/helper-remap-async-to-generator`)
- @babel/helper-replace-supers@7.29.7 (`  @babel/helper-replace-supers`)
- @babel/helper-skip-transparent-expression-wrappers@7.29.7 (`  @babel/helper-skip-transparent-expression-wrappers`)
- @babel/helper-wrap-function@7.29.7 (`  @babel/helper-wrap-function`)
- @babel/plugin-bugfix-firefox-class-in-computed-class-key@7.29.7 (`  @babel/plugin-bugfix-firefox-class-in-computed-class-key`)
- @babel/plugin-bugfix-safari-class-field-initializer-scope@7.29.7 (`  @babel/plugin-bugfix-safari-class-field-initializer-scope`)
- @babel/plugin-bugfix-safari-id-destructuring-collision-in-function-expression@7.29.7 (`  @babel/plugin-bugfix-safari-id-destructuring-collision-in-function-expression`)
- @babel/plugin-bugfix-safari-rest-destructuring-rhs-array@7.29.7 (`  @babel/plugin-bugfix-safari-rest-destructuring-rhs-array`)
- @babel/plugin-bugfix-v8-spread-parameters-in-optional-chaining@7.29.7 (`  @babel/plugin-bugfix-v8-spread-parameters-in-optional-chaining`)
- @babel/plugin-bugfix-v8-static-class-fields-redefine-readonly@7.29.7 (`  @babel/plugin-bugfix-v8-static-class-fields-redefine-readonly`)
- @babel/plugin-proposal-decorators@7.29.7 (`  @babel/plugin-proposal-decorators`)
- @babel/plugin-proposal-private-property-in-object@7.21.0-placeholder-for-preset-env.2 (`  @babel/plugin-proposal-private-property-in-object`)
- @babel/plugin-syntax-decorators@7.29.7 (`  @babel/plugin-syntax-decorators`)
- @babel/plugin-syntax-import-assertions@7.29.7 (`  @babel/plugin-syntax-import-assertions`)
- @babel/plugin-syntax-import-attributes@7.29.7 (`  @babel/plugin-syntax-import-attributes`)
- @babel/plugin-syntax-jsx@7.29.7 (`  @babel/plugin-syntax-jsx`)
- @babel/plugin-syntax-typescript@7.29.7 (`  @babel/plugin-syntax-typescript`)
- @babel/plugin-syntax-unicode-sets-regex@7.18.6 (`  @babel/plugin-syntax-unicode-sets-regex`)
- @babel/plugin-transform-arrow-functions@7.29.7 (`  @babel/plugin-transform-arrow-functions`)
- @babel/plugin-transform-async-generator-functions@7.29.7 (`  @babel/plugin-transform-async-generator-functions`)
- @babel/plugin-transform-async-to-generator@7.29.7 (`  @babel/plugin-transform-async-to-generator`)
- @babel/plugin-transform-block-scoped-functions@7.29.7 (`  @babel/plugin-transform-block-scoped-functions`)
- @babel/plugin-transform-block-scoping@7.29.7 (`  @babel/plugin-transform-block-scoping`)
- @babel/plugin-transform-class-properties@7.29.7 (`  @babel/plugin-transform-class-properties`)
- @babel/plugin-transform-class-static-block@7.29.7 (`  @babel/plugin-transform-class-static-block`)
- @babel/plugin-transform-classes@7.29.7 (`  @babel/plugin-transform-classes`)
- @babel/plugin-transform-computed-properties@7.29.7 (`  @babel/plugin-transform-computed-properties`)
- @babel/plugin-transform-destructuring@7.29.7 (`  @babel/plugin-transform-destructuring`)
- @babel/plugin-transform-dotall-regex@7.29.7 (`  @babel/plugin-transform-dotall-regex`)
- @babel/plugin-transform-duplicate-keys@7.29.7 (`  @babel/plugin-transform-duplicate-keys`)
- @babel/plugin-transform-duplicate-named-capturing-groups-regex@7.29.7 (`  @babel/plugin-transform-duplicate-named-capturing-groups-regex`)
- @babel/plugin-transform-dynamic-import@7.29.7 (`  @babel/plugin-transform-dynamic-import`)
- @babel/plugin-transform-explicit-resource-management@7.29.7 (`  @babel/plugin-transform-explicit-resource-management`)
- @babel/plugin-transform-exponentiation-operator@7.29.7 (`  @babel/plugin-transform-exponentiation-operator`)
- @babel/plugin-transform-export-namespace-from@7.29.7 (`  @babel/plugin-transform-export-namespace-from`)
- @babel/plugin-transform-for-of@7.29.7 (`  @babel/plugin-transform-for-of`)
- @babel/plugin-transform-function-name@7.29.7 (`  @babel/plugin-transform-function-name`)
- @babel/plugin-transform-json-strings@7.29.7 (`  @babel/plugin-transform-json-strings`)
- @babel/plugin-transform-literals@7.29.7 (`  @babel/plugin-transform-literals`)
- @babel/plugin-transform-logical-assignment-operators@7.29.7 (`  @babel/plugin-transform-logical-assignment-operators`)
- @babel/plugin-transform-member-expression-literals@7.29.7 (`  @babel/plugin-transform-member-expression-literals`)
- @babel/plugin-transform-modules-amd@7.29.7 (`  @babel/plugin-transform-modules-amd`)
- @babel/plugin-transform-modules-commonjs@7.29.7 (`  @babel/plugin-transform-modules-commonjs`)
- @babel/plugin-transform-modules-systemjs@7.29.8 (`  @babel/plugin-transform-modules-systemjs`)
- @babel/plugin-transform-modules-umd@7.29.7 (`  @babel/plugin-transform-modules-umd`)
- @babel/plugin-transform-named-capturing-groups-regex@7.29.7 (`  @babel/plugin-transform-named-capturing-groups-regex`)
- @babel/plugin-transform-new-target@7.29.7 (`  @babel/plugin-transform-new-target`)
- @babel/plugin-transform-nullish-coalescing-operator@7.29.7 (`  @babel/plugin-transform-nullish-coalescing-operator`)
- @babel/plugin-transform-numeric-separator@7.29.7 (`  @babel/plugin-transform-numeric-separator`)
- @babel/plugin-transform-object-rest-spread@7.29.7 (`  @babel/plugin-transform-object-rest-spread`)
- @babel/plugin-transform-object-super@7.29.7 (`  @babel/plugin-transform-object-super`)
- @babel/plugin-transform-optional-catch-binding@7.29.7 (`  @babel/plugin-transform-optional-catch-binding`)
- @babel/plugin-transform-optional-chaining@7.29.7 (`  @babel/plugin-transform-optional-chaining`)
- @babel/plugin-transform-parameters@7.29.7 (`  @babel/plugin-transform-parameters`)
- @babel/plugin-transform-private-methods@7.29.7 (`  @babel/plugin-transform-private-methods`)
- @babel/plugin-transform-private-property-in-object@7.29.7 (`  @babel/plugin-transform-private-property-in-object`)
- @babel/plugin-transform-property-literals@7.29.7 (`  @babel/plugin-transform-property-literals`)
- @babel/plugin-transform-regenerator@7.29.8 (`  @babel/plugin-transform-regenerator`)
- @babel/plugin-transform-regexp-modifiers@7.29.7 (`  @babel/plugin-transform-regexp-modifiers`)
- @babel/plugin-transform-reserved-words@7.29.7 (`  @babel/plugin-transform-reserved-words`)
- @babel/plugin-transform-runtime@7.29.7 (`  @babel/plugin-transform-runtime`)
- semver@6.3.1 (`  @babel/plugin-transform-runtime/semver`)
- @babel/plugin-transform-shorthand-properties@7.29.7 (`  @babel/plugin-transform-shorthand-properties`)
- @babel/plugin-transform-spread@7.29.8 (`  @babel/plugin-transform-spread`)
- @babel/plugin-transform-sticky-regex@7.29.7 (`  @babel/plugin-transform-sticky-regex`)
- @babel/plugin-transform-template-literals@7.29.7 (`  @babel/plugin-transform-template-literals`)
- @babel/plugin-transform-typeof-symbol@7.29.7 (`  @babel/plugin-transform-typeof-symbol`)
- @babel/plugin-transform-typescript@7.29.9 (`  @babel/plugin-transform-typescript`)
- @babel/plugin-transform-unicode-escapes@7.29.7 (`  @babel/plugin-transform-unicode-escapes`)
- @babel/plugin-transform-unicode-property-regex@7.29.7 (`  @babel/plugin-transform-unicode-property-regex`)
- @babel/plugin-transform-unicode-regex@7.29.7 (`  @babel/plugin-transform-unicode-regex`)
- @babel/plugin-transform-unicode-sets-regex@7.29.7 (`  @babel/plugin-transform-unicode-sets-regex`)
- @babel/preset-env@7.29.7 (`  @babel/preset-env`)
- babel-plugin-polyfill-corejs3@0.14.2 (`  @babel/preset-env/babel-plugin-polyfill-corejs3`)
- semver@6.3.1 (`  @babel/preset-env/semver`)
- @babel/preset-modules@0.1.6-no-external-plugins (`  @babel/preset-modules`)
- @babel/preset-typescript@7.29.7 (`  @babel/preset-typescript`)
- @clack/core@1.4.3 (`  @clack/core`)
- @clack/prompts@1.7.0 (`  @clack/prompts`)
- @emnapi/core@1.4.5 (`  @emnapi/core`)
- @emnapi/runtime@1.4.5 (`  @emnapi/runtime`)
- @emnapi/wasi-threads@1.0.4 (`  @emnapi/wasi-threads`)
- @isaacs/cliui@8.0.2 (`  @isaacs/cliui`)
- string-width@5.1.2 (`  @isaacs/cliui/string-width`)
- emoji-regex@9.2.2 (`  @isaacs/cliui/string-width/emoji-regex`)
- wrap-ansi@8.1.0 (`  @isaacs/cliui/wrap-ansi`)
- ansi-styles@6.2.3 (`  @isaacs/cliui/wrap-ansi/ansi-styles`)
- @jest/diff-sequences@30.0.1 (`  @jest/diff-sequences`)
- @napi-rs/wasm-runtime@0.2.4 (`  @napi-rs/wasm-runtime`)
- @emnapi/core@1.11.3 (`  @napi-rs/wasm-runtime/@emnapi/core`)
- @emnapi/wasi-threads@1.2.3 (`  @napi-rs/wasm-runtime/@emnapi/core/@emnapi/wasi-threads`)
- @emnapi/runtime@1.11.3 (`  @napi-rs/wasm-runtime/@emnapi/runtime`)
- @nx/devkit@23.2.0 (`  @nx/devkit`)
- minimatch@10.2.5 (`  @nx/devkit/minimatch`)
- brace-expansion@5.0.9 (`  @nx/devkit/minimatch/brace-expansion`)
- @nx/js@23.2.0 (`  @nx/js`)
- npm-run-path@4.0.1 (`  @nx/js/npm-run-path`)
- picomatch@4.0.4 (`  @nx/js/picomatch`)
- @nx/nx-darwin-arm64@23.2.0 (`  @nx/nx-darwin-arm64`)
- @nx/nx-darwin-x64@23.2.0 (`  @nx/nx-darwin-x64`)
- @nx/nx-freebsd-x64@23.2.0 (`  @nx/nx-freebsd-x64`)
- @nx/nx-linux-arm-gnueabihf@23.2.0 (`  @nx/nx-linux-arm-gnueabihf`)
- @nx/nx-linux-arm64-gnu@23.2.0 (`  @nx/nx-linux-arm64-gnu`)
- @nx/nx-linux-arm64-musl@23.2.0 (`  @nx/nx-linux-arm64-musl`)
- @nx/nx-linux-x64-gnu@23.2.0 (`  @nx/nx-linux-x64-gnu`)
- @nx/nx-linux-x64-musl@23.2.0 (`  @nx/nx-linux-x64-musl`)
- @nx/nx-win32-arm64-msvc@23.2.0 (`  @nx/nx-win32-arm64-msvc`)
- @nx/nx-win32-x64-msvc@23.2.0 (`  @nx/nx-win32-x64-msvc`)
- @nx/workspace@23.2.0 (`  @nx/workspace`)
- picomatch@4.0.4 (`  @nx/workspace/picomatch`)
- @nxlv/python@23.0.2 (`  @nxlv/python`)
- chalk@5.6.2 (`  @nxlv/python/chalk`)
- glob@10.5.0 (`  @nxlv/python/glob`)
- minimatch@9.0.9 (`  @nxlv/python/glob/minimatch`)
- path-scurry@1.11.1 (`  @nxlv/python/glob/path-scurry`)
- lru-cache@10.4.3 (`  @nxlv/python/glob/path-scurry/lru-cache`)
- minimatch@10.2.5 (`  @nxlv/python/minimatch`)
- brace-expansion@5.0.9 (`  @nxlv/python/minimatch/brace-expansion`)
- @pkgjs/parseargs@0.11.0 (`  @pkgjs/parseargs`)
- @renovatebot/pep440@5.0.1 (`  @renovatebot/pep440`)
- @tybys/wasm-util@0.9.0 (`  @tybys/wasm-util`)
- @yarnpkg/lockfile@1.1.0 (`  @yarnpkg/lockfile`)
- @zkochan/js-yaml@0.0.7 (`  @zkochan/js-yaml`)
- argparse@2.0.1 (`  @zkochan/js-yaml/argparse`)
- agent-base@6.0.2 (`  agent-base`)
- archiver@8.0.0 (`  archiver`)
- readable-stream@4.8.0 (`  archiver/readable-stream`)
- tar-stream@3.2.2 (`  archiver/tar-stream`)
- async@3.2.6 (`  async`)
- axios@1.18.1 (`  axios`)
- https-proxy-agent@5.0.1 (`  axios/https-proxy-agent`)
- b4a@1.9.0 (`  b4a`)
- babel-plugin-const-enum@1.2.0 (`  babel-plugin-const-enum`)
- babel-plugin-polyfill-corejs2@0.4.17 (`  babel-plugin-polyfill-corejs2`)
- semver@6.3.1 (`  babel-plugin-polyfill-corejs2/semver`)
- babel-plugin-polyfill-corejs3@0.13.0 (`  babel-plugin-polyfill-corejs3`)
- babel-plugin-polyfill-regenerator@0.6.8 (`  babel-plugin-polyfill-regenerator`)
- babel-plugin-transform-typescript-metadata@0.3.2 (`  babel-plugin-transform-typescript-metadata`)
- bare-events@2.9.2 (`  bare-events`)
- bare-fs@4.8.4 (`  bare-fs`)
- bare-path@3.1.2 (`  bare-path`)
- bare-stream@2.13.4 (`  bare-stream`)
- bare-url@2.5.5 (`  bare-url`)
- bl@4.1.0 (`  bl`)
- buffer@5.7.1 (`  bl/buffer`)
- buffer-crc32@1.0.0 (`  buffer-crc32`)
- buffer-from@1.1.2 (`  buffer-from`)
- chalk-template@1.1.3 (`  chalk-template`)
- chalk@5.6.2 (`  chalk-template/chalk`)
- cli-cursor@3.1.0 (`  cli-cursor`)
- cli-spinners@2.6.1 (`  cli-spinners`)
- cliui@8.0.1 (`  cliui`)
- string-width@4.2.3 (`  cliui/string-width`)
- emoji-regex@8.0.0 (`  cliui/string-width/emoji-regex`)
- strip-ansi@6.0.1 (`  cliui/strip-ansi`)
- clone@1.0.4 (`  clone`)
- columnify@1.6.0 (`  columnify`)
- strip-ansi@6.0.1 (`  columnify/strip-ansi`)
- command-exists@1.2.9 (`  command-exists`)
- compress-commons@7.0.1 (`  compress-commons`)
- readable-stream@4.8.0 (`  compress-commons/readable-stream`)
- core-js-compat@3.50.0 (`  core-js-compat`)
- core-util-is@1.0.3 (`  core-util-is`)
- crc32-stream@7.0.1 (`  crc32-stream`)
- readable-stream@4.8.0 (`  crc32-stream/readable-stream`)
- defaults@1.0.4 (`  defaults`)
- dotenv@16.4.7 (`  dotenv`)
- dotenv-expand@12.0.3 (`  dotenv-expand`)
- eastasianwidth@0.2.0 (`  eastasianwidth`)
- ejs@5.0.1 (`  ejs`)
- end-of-stream@1.4.5 (`  end-of-stream`)
- events-universal@1.0.1 (`  events-universal`)
- fast-fifo@1.3.2 (`  fast-fifo`)
- fast-string-truncated-width@3.0.3 (`  fast-string-truncated-width`)
- fast-string-width@3.0.2 (`  fast-string-width`)
- fast-wrap-ansi@0.2.0 (`  fast-wrap-ansi`)
- file-uri-to-path@2.0.0 (`  file-uri-to-path`)
- flat@5.0.2 (`  flat`)
- follow-redirects@1.16.0 (`  follow-redirects`)
- foreground-child@3.3.1 (`  foreground-child`)
- fs-constants@1.0.0 (`  fs-constants`)
- fs-extra@11.4.1 (`  fs-extra`)
- universalify@2.0.1 (`  fs-extra/universalify`)
- get-caller-file@2.0.5 (`  get-caller-file`)
- is-fullwidth-code-point@3.0.0 (`  is-fullwidth-code-point`)
- is-interactive@1.0.0 (`  is-interactive`)
- is-unicode-supported@0.1.0 (`  is-unicode-supported`)
- isarray@1.0.0 (`  isarray`)
- jackspeak@3.4.3 (`  jackspeak`)
- jsonfile@6.2.1 (`  jsonfile`)
- universalify@2.0.1 (`  jsonfile/universalify`)
- lazystream@1.0.1 (`  lazystream`)
- readable-stream@2.3.8 (`  lazystream/readable-stream`)
- safe-buffer@5.1.2 (`  lazystream/readable-stream/safe-buffer`)
- string_decoder@1.1.1 (`  lazystream/readable-stream/string_decoder`)
- lodash.debounce@4.0.8 (`  lodash.debounce`)
- log-symbols@4.1.0 (`  log-symbols`)
- mimic-fn@2.1.0 (`  mimic-fn`)
- normalize-path@3.0.0 (`  normalize-path`)
- nx@23.2.0 (`  nx`)
- argparse@2.0.1 (`  nx/argparse`)
- brace-expansion@5.0.9 (`  nx/brace-expansion`)
- buffer@5.7.1 (`  nx/buffer`)
- emoji-regex@8.0.0 (`  nx/emoji-regex`)
- escape-string-regexp@1.0.5 (`  nx/escape-string-regexp`)
- figures@3.2.0 (`  nx/figures`)
- https-proxy-agent@5.0.1 (`  nx/https-proxy-agent`)
- ignore@7.0.5 (`  nx/ignore`)
- minimatch@10.2.5 (`  nx/minimatch`)
- npm-run-path@4.0.1 (`  nx/npm-run-path`)
- semver@7.8.4 (`  nx/semver`)
- signal-exit@3.0.7 (`  nx/signal-exit`)
- string-width@4.2.3 (`  nx/string-width`)
- strip-ansi@6.0.1 (`  nx/strip-ansi`)
- which@3.0.1 (`  nx/which`)
- onetime@5.1.2 (`  onetime`)
- open@10.1.0 (`  open`)
- ora@5.4.1 (`  ora`)
- strip-ansi@6.0.1 (`  ora/strip-ansi`)
- package-json-from-dist@1.0.1 (`  package-json-from-dist`)
- process-nextick-args@2.0.1 (`  process-nextick-args`)
- proxy-from-env@2.1.0 (`  proxy-from-env`)
- readable-stream@3.6.2 (`  readable-stream`)
- readdir-glob@3.0.0 (`  readdir-glob`)
- minimatch@10.2.6 (`  readdir-glob/minimatch`)
- brace-expansion@5.0.9 (`  readdir-glob/minimatch/brace-expansion`)
- require-directory@2.1.1 (`  require-directory`)
- restore-cursor@3.1.0 (`  restore-cursor`)
- signal-exit@3.0.7 (`  restore-cursor/signal-exit`)
- source-map-support@0.5.19 (`  source-map-support`)
- streamx@2.28.1 (`  streamx`)
- string-width@4.2.3 (`  string-width-cjs`)
- emoji-regex@8.0.0 (`  string-width-cjs/emoji-regex`)
- strip-ansi@6.0.1 (`  string-width-cjs/strip-ansi`)
- strip-ansi@6.0.1 (`  strip-ansi-cjs`)
- tar-stream@2.2.0 (`  tar-stream`)
- teex@1.0.1 (`  teex`)
- text-decoder@1.2.7 (`  text-decoder`)
- tmp@0.2.7 (`  tmp`)
- uuid@9.0.1 (`  uuid`)
- wcwidth@1.0.1 (`  wcwidth`)
- wrap-ansi@7.0.0 (`  wrap-ansi`)
- wrap-ansi@7.0.0 (`  wrap-ansi-cjs`)
- string-width@4.2.3 (`  wrap-ansi-cjs/string-width`)
- emoji-regex@8.0.0 (`  wrap-ansi-cjs/string-width/emoji-regex`)
- strip-ansi@6.0.1 (`  wrap-ansi-cjs/strip-ansi`)
- string-width@4.2.3 (`  wrap-ansi/string-width`)
- emoji-regex@8.0.0 (`  wrap-ansi/string-width/emoji-regex`)
- strip-ansi@6.0.1 (`  wrap-ansi/strip-ansi`)
- y18n@5.0.8 (`  y18n`)
- yargs@17.7.2 (`  yargs`)
- string-width@4.2.3 (`  yargs/string-width`)
- emoji-regex@8.0.0 (`  yargs/string-width/emoji-regex`)
- strip-ansi@6.0.1 (`  yargs/string-width/strip-ansi`)
- zip-stream@7.0.5 (`  zip-stream`)
- readable-stream@4.8.0 (`  zip-stream/readable-stream`)

## 2. Users of Nx

Counts from a grep over tracked, non-ticket files (`scan.json`, 308 files): import or require of an Nx package 142 lines (135 in tests, 7 in source); path references (`node_modules/nx`, `.nx/installation`, `nx.json`) 446 lines (69 source or config, 372 tests, 5 fixtures); Nx command or output text 234 lines (39 source or config, 193 tests); `@nx/…` executors or generators 3 lines (tests). Read: the source and configs listed below. Concluded from the grep: the rest are test fixtures or text.

Source and config (read):

| Where | Kind | Resolves today | Breaks without root `node_modules/nx`? | Replace with |
|---|---|---|---|---|
| `🔌️nx-plugin/📤️arguments/🟨️.mjs:75,76,78,87,133` | `require.resolve("nx/…")`, dynamic `require` | `nxInstalledRequireV1`, i.e. `.nx/installation` | no | none |
| `🔌️nx-plugin/🏃️execution/🟨️.mjs:8` | `require.resolve("nx/executors.json")` | `.nx/installation` | no | none |
| `🛠️tools/🔌️sdk/🟦️.ts:30,46` | `locate("nx/bin/nx.js")`, `resolve("nx/package.json")` | `.nx/installation` | no | none |
| `🚀️bootstrap/📜️script.ts:485` | `createRequire(nxCli).resolve("nx/src/daemon/server/start.js")` | depends on `nxCli`, not traced | not verified | check `nxCli` is the installation path |
| `🩹️patches/nx@23.2.0.patch` | patch of the `nx` package | applied to the managed copy | no (tools member keeps `semio.toolPatches`) | none |
| `🕸️graph/🔏️seal/🟦️.ts:69`, `📌️generation/🟦️.ts:12` | identity file paths under `.nx/installation/node_modules/nx` | installation | no; a missing file is tolerated at `:69` | none |
| `🧶️nx/📐️conformance/🟦️.ts:24` | writes `$schema: ../node_modules/nx/schemas/project-schema.json` into fixtures | text only | editor hint only | point at `.nx/installation` if wanted |
| `nx.json:2` | `$schema ./.nx/installation/…` | installation | no | none |
| `🎓️teaching/…/package.json:2` (3 files) and `💻️client/🛠️developer-tools/📋️project.json:11` | `$schema ../…/node_modules/nx/schemas/…` | text only | editor schema hint only | drop or repoint |
| `📋️project.json` (root, 54 `repo:script`, 2 `repo:noop`, `:1730` etc.) | `{workspaceRoot}/nx.json` input names | text | no | none |
| `.github/workflows/build-system.yml:76,637,640-643`, `.github/actions/cache-proof/action.yml:10` | `repo --tool=nx affected …`, nx cache proof, matrix `[bazel, nx]` | `repo` binary; Nx from `.nx/installation` only after `repo tools setup nx` | **yes, unless a step runs `repo tools setup nx`** (plan B2/C) | add `repo tools setup nx` to the parity job |
| `.devcontainer/` | none found by grep | — | no | none |
| eslint, vite, tsconfig configs | none found (scan covered all tracked `.ts/.mjs/.cjs/.js/.json` outside tickets) | — | no | none |

Tests that break without the root copy (bare `require("nx/…")` or `require("@nx/devkit")`, resolved from the test file up to root `node_modules`):
- `🏗️build/🧪️tests/🕸️graph/🔌️nx-engine/🟦️.ts:39`
- `⚡️caching/🧪️tests/🎚️build-mode/🟦️.ts:125,126`
- `⚡️caching/🧪️tests/🧬️generator-ownership/🟦️.ts:42`
- `⚡️caching/🧪️tests/🎯️selected-runtime/🟦️.ts:12,13`
- `⚡️caching/🧪️tests/⚡️cache-contracts/🟦️.ts:25`; `…/🧾️command-inputs/🟦️.ts:204,231`
- `⚡️caching/🧪️tests/🕸️daemon/🟦️.ts:128`; `…/📥️journal/🟦️.ts:22,118,206`
- `⚡️caching/🧪️tests/🔒️trunk-lockfile/🟦️.ts:67`
- `⚡️caching/🧪️tests/🌎️hub/🟦️.ts:20`
- `⚡️caching/📇️inventory/🧪️tests/🕸️coverage/🟦️.ts:10,11` (`@nx/devkit` and `nx`)
Count: 14 files, about 20 lines. Replacement: `createRequire(<root>/.nx/installation/package.json)`, the pattern already used in `🎚️build-mode/🟦️.ts:43`. Not verified: that each of these files has no other root path.

Other tests: about 370 path and text hits in tests, mostly writing a `nx.json` into temp workspaces or checking `.nx/installation`. They do not need the root copy. Tests that run `node_modules/nx/dist/bin/nx.js` inside a toolkit root (`🎚️build-mode/🔐️custody/🟦️.ts:20`, `🧊️native-runtime/🟦️.ts:86`, `🧊️native-renderer-outputs/🟦️.ts:58`, `🛑️coordinator/🟦️.ts:23`) depend on how that toolkit root is built; not verified.

What must be replaced first: the 14 bare test requires above, and the CI parity step (`tools setup nx`). Source code already resolves through the managed installation.

Whole `@semio-tech/nx-bootstrap-tools`: it must stay. It is our bootstrap code (recipe, consent, activation), not Nx. Only its three Nx dependencies (`nx`, `@nx/js`, `@nxlv/python`) move to a recipe manifest outside `workspaces`, as plan B2 step 5 says.

Not read: the parity comparison script in this ticket (`ports/graph-without-nx/compare-producers.py`), and the full CI workflow beyond the grep lines.

## 3. What a relink would need

- Lock difference, current lock vs accepted lock: no package added, no version change (lock-imports: "new []; other version []"). The removal alone needs nothing from the registry.
- Resolution check (offline, own script): no remaining package points at a removed package; no edge resolves to another version; 36 unresolved optional peers (for example `pg-native`, `prettier`, `canvas`, `vitest`'s optional deps) were already unresolved in the current lock.
- Installed generation `.cache/b/d/m/j/2284918eb79014cc363f` (root `node_modules` points there): its `bun.lock` has the same 1786 keys. All 1387 installable remaining packages are there with identical `name@version`. The 134 workspace links differ only in path (`w/N`). The generation also holds `nx`, `@nx/*`, `@nxlv/*` today.
- Folder check (weaker): 365 lock-implied folders are absent from `node_modules`. 334 are platform-specific packages for other OSes. 31 are probably hoisted differently; not verified.
- Local package store: `.cache/b/d/m/bun-cache`, a plain local directory (only `.cache/b/o/m` is a mounted disk image, so the store can be read here). It holds 2505 entries. Of the 1387, 1067 are present by `name@version`. 320 are absent: about 307 platform binaries for other OSes, and 13 others:
  `@rolldown/pluginutils@1.0.0-rc.3`, `gensync@1.0.0-beta.2`, `gltf-validator@2.0.0-dev.3.10`, `unenv@2.0.0-rc.24`, `@emnapi/core@1.11.2`, `@emnapi/core@1.9.2`, `@emnapi/core@1.11.0`, `@emnapi/runtime@1.11.2`, `@emnapi/runtime@1.9.2`, `@emnapi/runtime@1.11.0`, `@emnapi/wasi-threads@1.2.2`, `@emnapi/wasi-threads@1.2.1`, `@emnapi/wasi-threads@1.2.2`.
- Sizes: not recorded in the lock (integrity hashes only) and not measured here.
- Nothing is missing from the installed generation, so an offline relink should need no download. Bun was not run, so this is not proven.

## Unclear
- Whether Bun relinks offline (not run here; earlier attempt failed for lack of registry answers).
- The 31 folder cases and `bootstrap/📜️script.ts:485`.
- The CI parity job's exact setup steps and the parity comparison script.
- Nested lock entries of `s9b/bun.lock.accepted` were compared only at top level.
