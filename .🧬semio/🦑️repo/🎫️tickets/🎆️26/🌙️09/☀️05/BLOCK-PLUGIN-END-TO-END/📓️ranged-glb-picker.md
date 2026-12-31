# Ranged GLB admission in the Block browser picker

Both model intake paths now validate an existing GLB using its header, JSON, BIN header, and the fields required by SEMIO BRep extensions. The shared validator reads native source identity prefixes and exact drawing topology ranges. It checks full declared attachment extents before using those ranges. The original immutable File remains the basis for custody, with no reconstruction of geometry or Pack bytes. OBJ, STL, PLY and GLTF keep their existing conversion and bounded reads.

The neutral 10 MiB mesh with a late original BRep attachment previously read the complete file before validation. Its range test now observes fewer than 6 KiB of input reads during normalization, with each read under 2 KiB. It independently checks the emitted GLB with the Khronos validator and compares every output byte. Invalid late source extent and AbortSignal cancellation have direct regression cases. The full model and signed catalog suites cover large text mesh conversion, in-flight reader cancellation and existing GLB assemblies.

The Puzzle catalog picker had reverted to allocating a contiguous copy of the archive. It again reads the stored ZIP directory first, verifies CRC before staging, checks GLB container framing in bounded windows, and preserves the exact manifest and selected Blob slices. The strengthened ZIP test verifies the first read is the archive end record. The real ranged writer-to-picker harness preserved an 819,824-byte GLB with the embedded 19,169-byte BRep. Python independently verified the ZIP CRC and exact complete bytes.

- Ranged GLB fixture, scoped TypeScript and 184 picker, conversion and signed shell cases passed in 20261230T190559232Z-27330-uvf7f4.
- Ranged ZIP picker passed 16 focused cases in 20261230T190819037Z-33677-76vll0.
- Current combined source types and the retained Block-to-Puzzle component exchange passed in 20261230T190850005Z-35398-7ib126.
- The previous Pages receipt served all three entrypoints and matched their HTML hashes in 20261230T190619557Z-28411-6st1co.

These checks cover retained GLB and catalog components. Standalone large BRep import still requires the source-bound reader, transactional writer and mounted commit to be connected. The complete Block-to-Puzzle browser matrix still awaits a fresh Pages candidate.

The final combined pass after restoring directory-first catalog admission covered 41 focused Bun cases and all 184 Vitest cases in 20261230T190905317Z-36259-yb3lwz.

The live React renderer now validates attachment buffer views as uncompressed spans and borrows them from the already loaded embedded GLB buffer. This avoids Three.js's per-buffer-view copy of the original Pack. The drawing tests exercised original-only, paired, and placed assembly sources, plus overlapping and compressed BRep attachment refusal. Scoped renderer TypeScript and three focused clean drawing cases passed in 20261230T191224512Z-45060-ybmnue.
