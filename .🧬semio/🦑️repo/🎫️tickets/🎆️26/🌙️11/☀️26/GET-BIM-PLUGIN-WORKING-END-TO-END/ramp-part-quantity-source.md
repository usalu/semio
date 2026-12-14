# Ramp quantity sources

IfcOpenShell independently read both historical captures. Flight products #2132 and #2138 have [Length, Width] of [3.75, 1.2] and [2.75, 1.2]. Landing slabs #2144, #2150 and #2156 each have [Width, Length] of [1.2, 1.5]. Parent ramp #2126 has [Length, Width, Height, GrossArea, GrossVolume] of [11, 1.2, 0.5, 13.2, 2.64].

The warm flight and landing quantities use the inferred run's `RampFlight.length`, `RampLanding.length` and width. A private proof captures these directly from the completed two-segment ramp run, binding the snapshot scope, ramp ordinal, part kind and part index. The writer must also authenticate the issued part product.

The parent ramp uses the inferred run length and rise, the authored width, the area of its strip outline, and signed volume from BODY solid groups. The latter is not generally equivalent to a simple width, length and thickness product; no parent volume proof is staged. Existing run preparation inherits source-key and storey lookup costs. The part donor and local adapter passed rustfmt parsing but were not compiled or replayed.

A private parent-ramp cursor has subsequently been staged. It measures the six original strip-outline edges and 52 world-space body triangle candidates one at a time, retaining the source scope and the already-paid run rise. Its source references and method signatures were inspected, and it passed rustfmt parsing. It has not been compiled or compared by execution with the warm inference; the IFC quantity rows remain the numeric reference.
