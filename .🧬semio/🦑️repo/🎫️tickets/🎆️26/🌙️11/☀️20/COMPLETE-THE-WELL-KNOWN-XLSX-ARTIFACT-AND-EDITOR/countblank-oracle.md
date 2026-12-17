# COUNTBLANK Independent Oracle

`countblank-libreoffice.py` writes the neutral COUNTBLANK fixture as an XLSX workbook and recalculates it in LibreOffice. The observed outputs are 5 for the mixed ten-cell range, 1,048,571 for the full sparse column, and 697,086 for the wide empty rectangle. The fixture includes zero, text, boolean, a formula producing an empty string, a formula error, and a formula referencing a vacant cell.

The calculation implementation subtracts stored cells from validated rectangle cardinality and inspects stored values, preserving array cache invalidation and unresolved dependency handling. A formula whose direct reference is empty yields numeric zero rather than a blank result. Formula empty strings are counted, and Excel errors are not counted.

The calculation tests include fixture agreement, transitive cache invalidation, unsupported dependencies, and stable versus stale array caches. Cargo tests were deferred while the shared build queue is active.
