# Paint-2D press compile correction

The action builder used an undefined `press` identifier as a key. The key is now the literal `"press"`, matching the preflight string fields and the decided-press reader. A full build was not run while the publication graph was running.
