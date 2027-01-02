# Results chart metadata admission

The mounted chart previously trusted the parsed canvas layer array to contain only well-formed readout records. A null record before the readout metadata threw while looking for the chart header. A malformed series could also throw when the chart attempted to read its samples.

The readout now checks the nested header, series and point shapes declared by the existing chart schema. Valid series retain their sample order. Incomplete metadata cannot mount a readout, and an invalid record cannot suppress a valid accompanying chart. The provider's outer canvas records are untouched. Validation and the ordered-series check share one pass. Hover on an ordered series still uses binary search.

The pre-fix failure reproduced in `20270101T072706264Z-58356-xqgteu`. The current parser and independent Ajv 2020 agreed on all five fixture cases in `20270101T072729664Z-60921-wykqbo`. All nine mounted React/JSDOM interactions still passed in `20270101T072729654Z-60920-gzro4b`. The existing ordered fixtures passed ten D3 comparisons, including duplicates and rounded ties. The dense 1,024-sample search needed 22 coordinate reads against its 50-read limit in `20270101T072810845Z-65377-nco414`.

The permanent metadata cases are in the existing chart renderer suite. The canonical UI test barrel still imports the absent React host source-custody file owned by the shared renderer work. App channel 29 source landmarks passed in `20270101T072822833Z-66710-akhm8h`, which is a source-level result. A compiled release and browser proof are still pending.
