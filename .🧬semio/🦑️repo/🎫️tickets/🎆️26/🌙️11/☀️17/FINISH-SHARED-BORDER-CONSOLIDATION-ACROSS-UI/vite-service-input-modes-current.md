# Vite service input modes

A retained artifact lease supplies its input recheck as the second callback argument. The loader used that slot for a private projection, so an ordinary listener treated the callback as projected artifact data and selected the wrong startup path. The listener now receives the recheck as a separate argument and uses the private projection only when it has captured one. The ordinary listener rechecks its held inputs before publishing its optimizer snapshot.

The retained-lease case failed before the change and passed afterward. The two mode cases execute the real entry function up to its startup capacity decision. SQLite independently checked their expected classification. Eleven focused tests passed, including owned listener routing, real Vite compiler admission, and optimizer drain. The repository TypeScript compiler found no errors in either changed root. A complete live service startup with retained artifacts was outside this run.
