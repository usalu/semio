# Automatic sweep image lease

The detached budget sweep uses `SEMIO_CACHE_BACKGROUND=1` and selected cache areas. Its 2026-12-09 log showed approximately 20.19 GiB free against a 22.75 GiB dynamic reserve; that triggered the selected-image foreground pressure drain. Its fair exclusive image request queued ahead of an active command's shared image request. The `--idle` command branch is not equivalent to this selected-area sweep.

The selected-image retirement mode now treats the existing background marker as idle intent, retaining selected areas and using zero-duration retirement attempts; explicit foreground collections retain the pressure drain. The reset continuation uses the existing yielding request, so subsequent readers can pass it. The compiler-active guard follows the same mode. A language-neutral fixture covers background and explicit idle selection, with a SQLite oracle and both retirement wait arguments. A pre-change static assertion failed because the selector did not exist.

The managed Bun invocation remained queued for memory and was cancelled. The registered Bun 1.4.2 native fallback ran the focused background selection and existing idle-versus-foreground drain tests: 2 passed, 0 failed, 16 assertions. The foreground cases retained the 180,000 ms drain while background and idle cases requested zero. Scoped `git diff --check` passed.
