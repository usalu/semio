# React mounted reload owner observation

The React local group callback snapshots `LoadedProgramState.handle` and verifies object identity when committing staged replacements (`ShellHost/🚀️plugin-lifecycle/🔄️reload-and-extension-callbacks/🟦️.ts:207–237,273–288`). The mounted Play gate observes progress and loaded/available labels, not the committed handle or activation tenure. A Hub generation or module digest identifies source content and may remain unchanged across reload; it is not proof of a distinct runtime owner. No existing user-facing observation of the committed handle was identified in the inspected path. An owner-change gate requires a normal lifecycle observation or a host test seam witnessing both actual predecessor and successor handles; status or timestamp alone is insufficient.

Read-only inspection; no build or runtime changes.
