# Keep the Overview selection safe when a task disappears

An Overview operator can leave a settled task selected while another client forgets it or the server prunes its history. When `SessionRemoved` removed the selected row, the numeric fallback could immediately select an unrelated active task. Enter, Stop, or Kill would then apply to the unrelated task.

The terminal event handler now holds an inert status row when a removed session owns the selected action. Passive updates and a retained filter preserve the status. Explicit keyboard movement, a click on another row, or an explicit filter change releases it. Removing an unrelated session preserves the current task. The status uses the existing English and German expired-selection label.

Six neutral vectors cover filtered and unfiltered selection, passive updates, unrelated removals, and explicit reacquisition. SQLite evaluated those vectors in run `20261216T071550475Z-84304-rkogci`. An exact-source Rust probe mounted the production Pane and rendering operations against the same vectors and passed alongside the existing Fleet selection law in run `20261216T071550478Z-84305-6zt5e7`. Rustfmt parsed the full event fixture in run `20261216T071646260Z-85933-mn4p07`.

This change followed the `3e96b667587b` source capture.

The repository source limits inventory measured the live terminal at 797 production lines, its core at 2,791 production and 2,844 test lines, and the complete terminal law suite at 3,295 test lines. All three units pass the active line, authored byte, and file boundaries in run `20261216T072405827Z-1946-dwo0bs`.

The linked terminal handler suite passed the bilingual full-removal case, including inert Enter, Stop, and Kill and explicit keyboard, pointer, or filter reacquisition. All four in-memory task-action tests passed in run `20261216T074504691Z-44508-xrle3c` against q0571dd release dependencies.
