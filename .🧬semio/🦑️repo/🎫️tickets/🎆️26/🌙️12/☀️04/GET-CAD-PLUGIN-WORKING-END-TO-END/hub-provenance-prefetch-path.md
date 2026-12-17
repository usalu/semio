# Retained CAD provenance prefetch path

Run 20261213T043746220Z-70368-evl9hz linked and staged the retained CAD component. The optional prefetch logged a 293 UTF-16-unit absolute path containing the CAD interaction Rust package prefix twice. The caller at native-build/🧩️component-pass/🟦️.ts:979 catches and logs prefetch errors.

The observer path-length guard is native-build/🟦️.ts:774–777. The prefetch at lines 895–909 reads newly written Cargo uplifted dep-info, parses its first dependency rule and processes only absolute source paths. Because path.resolve ignores the base when its source is absolute, the prefetch base cannot introduce this duplicated prefix. The parser is native-build/🧾️receipt/🟦️.ts:164–170. The exact upstream bytes producing the duplicated absolute path were not established.

Authoritative receipt construction at native-build/🟦️.ts:1028–1054 independently considers source-owner bases, requires target match and valid candidate files, rejects overlong candidate paths before probing, and records the unique valid base. A prefetch warning alone is therefore not a receipt failure; the later receipt must still satisfy full custody checks.
