# 🏡 Resident Snapshot Root Replacement

The graph slice subprocess inherited the resident service's working directory. When a snapshot lane was replaced at the same path, the resident still held the deleted directory; resolving scratch through \`process.cwd()\` and starting the child without an explicit working directory could fail with \`uv_cwd\`.

The slice worker now uses its request's workspace root for scratch discovery and child cwd; requests without a root retain their previous behavior. The regression starts a resident process inside a temporary workspace, replaces and removes its cwd, then checks the real slice child reports the replacement root. This filesystem scenario is skipped on Windows, where deleting a process's cwd is not supported.

Targeted check: \`repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🏷️worker-error/🟦️.ts' --test-name-pattern 'a slice worker starts in the replacement workspace'\` passed (1 test, 87 ms). The full suite was deferred while the release build is active.

The existing real-child error propagation test also passed separately (1 test, 72 ms), confirming the rootless worker path remains functional.
