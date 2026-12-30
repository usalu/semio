# Installer Owner Repair

The installer capture reported Reader missing defer_compiler_generated and a missing flight::compile_error_files. The source-limit Reader now explicitly sets false, retaining the strict generated-include rejection in the actual native source reader. The existing compiler error file extractor is called in production but had a cfg(test) gate; removing that gate exposes the existing implementation and its authored parser tests without changing parsing behavior.

The structural/SQLite check installer-owner-law.py was red in 20261220T214049474Z-51487-0265jg and green in 20261220T214059654Z-51749-ui8brh. Pinned nightly rustfmt parsed both owners in 20261220T214110613Z-51990-ecunhc. This is not a native installer build; the independent capacity owner repairs the separate read_with_charges error.
