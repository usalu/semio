# Draw live gradient browser acceptance

The Pages browser suite now includes the gradient-handle case in English and German. The case creates a rectangle through Draw, selects its linear fill in the inspector, and drags the fitted start handle. During the drag it waits for two consecutive matching interior samples that differ from the original fill. The sampled region lies below the original and moved axes and away from rectangle edges, selection handles, and gradient stops. The comparison uses decoded RGB pixels and a minimum changed area. After releasing the pointer, it checks that the committed result matches the held preview and that undo and redo restore the full canvas images.

- Eleven gradient, keyboard, clipboard, and touch oracle tests passed in `20261230T190038721Z-7354-3ocwwq`. The neutral gradient fixture covers changes outside the sampled interior, a single noisy pixel, small colour differences, and a real interior fill change.
- The JavaScript syntax check and browser-runner contract passed in `20261230T190029254Z-97175-gf5rxg` and `20261230T190029253Z-97176-v0cj33`.
- The gradient CLI rejected absent pins, a wrong manifest digest, and the correctly pinned installed preview before browser launch in `20261230T190138625Z-58660-kfherf`. The actual positive gradient interaction still awaits the production build.

The browser acceptance watcher `20261230T190053546Z-19878-2b3yss` is waiting for the same verified stage. Promotion watcher `20261230T190110693Z-37553-fcxc1t` is pinned to the updated acceptance run. Both producers, staging, acceptance, and promotion were confirmed live in `20261230T190138759Z-58659-9doxrc`. The candidate manifest is absent and the Pages checkout still contains the preview.
