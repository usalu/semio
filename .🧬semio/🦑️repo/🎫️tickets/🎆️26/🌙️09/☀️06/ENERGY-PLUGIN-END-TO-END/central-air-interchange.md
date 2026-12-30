# Central-air interchange

The editor and the application composer share the epJSON encoder for EnergyPlus IDF and epJSON output. The written subset omits central-air loop and equipment topology. Existing per-entity diagnostics reported the air-loop row but gave no finding for its attached design. A file could still be presented as runnable, including through a codec caller that does not render notices.

The shared encoder now emits the existing blocking diagnostic class for every authored central-air design. Its English and German wording directs authors to save the complete Energy model as JSON. This guard applies to both app routes and both text bridges that use the same encoder. Native JSON preserves the design and is covered by the same two-zone fixture. EnergyPlus export remains available for supported models, including BESTEST 600, and the participating encoder still reports approximation notices for its supported subset.

The independent Ajv coverage law accepted BESTEST 600 and refused the same two-zone fixture used by the browser and the native codec law in `20261228T061015981Z-41629-hcoc74`. The two-format Rust failure and native JSON round-trip test awaits the coordinated build.
