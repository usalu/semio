# Upper Bay contour progression

Private stage `ifc-shared-bay-circle-ordinal` manifest SHA-256 `4f005b21a3803215ef5e3abb63c34fee436a090b8bc5367b42214bc2acd60813` extends the existing real first-circle and outer-segment path to exact pairs Ground wall 11 / preceding material 10 and Upper wall 22 / preceding material 21. The allocated circle owner retains its wall ordinal and rechecks it on replay. The outer-input loan carries that ordinal into the nested original circle verifier; existing inner and closing validations borrow the same outer input. The original upper owner must pass the ordinal on every turn and revalidate the corresponding original curved-wall source proof and joins. Ordinal 21 material verification is a separate required predecessor.

Both modified child files passed tree-sitter syntax with controls in run `20261212T181339775Z-79647-es0hle`; the ordinal rejection test has not been run. No Rust typecheck, denial/replay/cancellation runtime test, or cumulative work-quote fit is proven.

Independent IfcOpenShell verified the language-neutral `ifc-upper-bay-contour-vectors.json` against the pinned historical capture in run `20261212T181409248Z-79938-hn1a8h`: Ground and Upper use the same circle axis, radii, trim endpoints and senses, and connector endpoints; the Upper predecessor is a material layer set usage. This comparison checks historical rows, not generated Rust.

The optional separate frontier candidate `ifc-curved-contour-frontier` checks the same-writer point/circle receipts and source key but is not itself an issued original geometry proof or a publication route. Source-backed caller validation remains mandatory.
