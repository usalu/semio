# Evaluation DSL Record Dependency

The evaluation payload selects the existing macro through the linked OS DSL facade. Its expansion explicitly uses the existing internal DSL record crate. The Norm live editor inherits that crate from the Norm workspace. Each affected Cargo.lock inherits one extra dependency under the live-editor package row. Independent TOML checks confirmed that every other package and dependency remained the same.

- ✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🎛️live-editor/📦️packages/🦀️rust/Cargo.toml
- ✏️s/🔌️plugins/📕️norm/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock
- ✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock
- ✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock
- 🌎️hub/Cargo.lock
