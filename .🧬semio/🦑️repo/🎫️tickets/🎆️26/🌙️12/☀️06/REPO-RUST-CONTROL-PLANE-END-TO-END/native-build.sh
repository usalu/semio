#!/bin/sh
# The builder of the native replica daemon of a unix machine (named by the machine's native/build.json): the updater runs it inside the PINNED sources (`$SEMIO_NATIVE_SOURCE`, the sealed copy of the worktree sources of one native digest), never inside the live tree, builds the release `repo` through the repo cargo admission and leaves it at the fixed path the build definition names.
set -e
cd "${SEMIO_NATIVE_SOURCE:-$(dirname "$0")/../../../../../../..}"
"$HOME/.local/bin/repo" cargo --store=shared --configuration=release -- build -p semio-framework-repo-cli --bin repo
mkdir -p .cache/f/native-build
cp "$(ls -t .cache/b/r/m/u/l/*/t-*/release/repo | head -1)" .cache/f/native-build/repo.part
mv .cache/f/native-build/repo.part .cache/f/native-build/repo
