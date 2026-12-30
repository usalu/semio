# Stdio XLSX release recovery

The table exchange now handles `XlsxCellValue::IsoDate`. A canonical ISO date or second-resolution local datetime that survives exact `Date::iso` roundtrip becomes a typed table date; any other spelling, timezone, subsecond precision or invalid date remains exact text with a new bilingual `DateReadAsText` loss. Formula cached values use the same recursive conversion. The neutral fixture covers date, datetime, fractional UTC, offset and invalid calendar value; an Ajv/JavaScript calendar check passed. The Rust snapshot regression and five source files parsed but were not compiled or executed.

The previously restored worksheet protection vocabulary was missing again while its number-format caller still imported it. Restored the namespace-aware switch and a native regression using the existing 10-case fixture; the independent JSDOM oracle passes all cases. These Stdio changes require the fresh native/WASI compilation and owned tests.
