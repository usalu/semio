# NodeGraph accessible outline regressions

Memoized rows used a per-row callback ref updated only during that row's render, so an unchanged row kept dispatching to the previous owner. The parent now owns a stable ref updated after commit; unchanged rows keep their DOM identity while their focus and edit actions reach the latest owner.

The pager is intentionally outside keyboard order while the outline is collapsed. Its keyboard test now activates the outline toggle first, then verifies Previous and Next retain focus at both aria-disabled boundaries.

Scoped Vitest under jsdom, one worker and cache/dependency exclusions: 2 files, 16 tests passed. No canvas or hover implementation was changed.
