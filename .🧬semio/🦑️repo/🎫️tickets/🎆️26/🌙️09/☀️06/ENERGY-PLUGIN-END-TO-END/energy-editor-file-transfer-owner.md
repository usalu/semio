# Editor file transfer source admission

The component build on cut `012ab7476870` exited during source admission when its editor closure reached the model initializer. The reported 3,449 bytes were the remaining budget; the initializer contributed 3,807 bytes. The native descriptor emitter had already built and staged successfully.

The preflight measured the production editor at 270,228 authored bytes against the standard 262,144-byte ceiling. It also found the native mutation crate at 296,615 bytes with 34 authored files, above the 32-file limit. The source-admission policy, unit overrides and scope of this preflight are documented in [the admission audit](source-admission-policy-audit.md).

The existing import, export and retained SVG preview source now compiles in the editor file-transfer crate. The editor uses that crate for Open, Save, result exports and paged media delivery. It also uses the existing model initializer crate as the single owner of the source previously mounted twice. The transfer law still uses Quick XML, ZIP and JSON to check the file contents, and the editor still tests its registered vector preview port.

The corrected production editor measures 236,196 bytes, 18 files and 3,179 active lines. The file-transfer crate and its mounted unit laws are independently below all three limits. Run `20261228T083611950Z-14965-msj8nj` reproduced the remaining native mutation breach and passed the editor. Run `20261228T083747090Z-18524-e5e1uz` used Smol TOML to verify the new crate path, direct dependency ownership and both selected lock records. The Rust grammar check and the independent SVG acceptance validator passed in `20261228T083638945Z-15957-x5p2kg` and `20261228T083638946Z-15959-50afvk`.

The editor library's native test configuration still exceeded the standard source ceilings at 411,344 bytes and 5,722 active lines in `20261228T083651348Z-16363-ez7get`. Its existing private test suite requires bounded test ownership independently of the production editor. The stale local test request finished only its managed snapshot and initial tool discovery before it was retired. A native compile and browser suite are still required.
