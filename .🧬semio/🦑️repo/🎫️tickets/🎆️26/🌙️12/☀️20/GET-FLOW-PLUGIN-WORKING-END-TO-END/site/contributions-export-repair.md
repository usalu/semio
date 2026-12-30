# Contribution event package export

The canonical installed-contributions publisher and subscriber were implemented in the kernel contribution JSON owner but omitted by its TypeScript package barrel, which the framework barrel reexports. The exact framework import therefore returned undefined for both before the repair (`20261228T104522561Z-34100-3vectb`). The kernel package now explicitly exports both existing functions; no delivery logic changed.

A real top-level framework import delivered the exact neutral event through EventTarget and stopped delivery on unsubscribe (`20261228T104539814Z-34640-wmkyx3`). The contribution-delivery suite, including a persistent assertion that the package exports the actual canonical functions, passed all 13 cases (`20261228T104601765Z-35146-gk788k`). No Cargo or release build was run.
