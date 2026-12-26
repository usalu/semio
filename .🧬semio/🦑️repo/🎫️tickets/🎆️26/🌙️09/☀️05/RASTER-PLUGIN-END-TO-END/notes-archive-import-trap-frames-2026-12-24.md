# 🧱️ Import Document trap: stack frame sizes (raster-colour, 2026-12-24)

Follows `site-archive-import-trap-2026-12-24.md`.

## Not resolved to names
The component is linked with `-C strip=symbols` (`diagnose-x/build5.py:86`), and the served (optimized) core modules of both sites were not found on disk. The only full core found (from `component-2`, 521,331 functions, before `wasm-opt`) does not contain the trapping offsets, so the stacks cannot be mapped.

## What that module does show (`wasm-frames.py`, shadow-stack prologues)
244,558 functions take a frame. Largest: 575,424 / 568,672 / 450,672 bytes; 247 take more than 64 KiB. The 41 largest together take 12.3 MB; the linked stack is 8 MiB. So 41 frames with no recursion **can** overflow the stack. This does not prove that these 41 do, and the measured module is not the served one.

## To decide it (one relink, no recompilation of the libraries)
Link the component with `-C strip=none` and `-C link-arg=-zstack-size=33554432`, then import again. If it passes, it is the stack; either way the trap's frames then have names. A larger stack is the test, not the fix: the fix is to move the large values of the named frames to the heap.
