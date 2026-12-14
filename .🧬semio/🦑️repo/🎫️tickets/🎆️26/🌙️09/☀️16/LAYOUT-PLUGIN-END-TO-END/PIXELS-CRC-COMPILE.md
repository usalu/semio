# Pixels CRC Compile Fix

The managed native build reported E0425 because the incremental PNG encoder referenced `crate::crc32_update`; the existing function is private to the crate’s `component` module. The encoder now addresses that owner directly. The run log contained one actual pixels codec error; subsequent mentions repeated its summary. The central build owns the rerun.
