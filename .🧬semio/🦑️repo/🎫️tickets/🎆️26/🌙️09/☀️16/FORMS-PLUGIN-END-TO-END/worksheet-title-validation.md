# Worksheet title validation preparation

The language-neutral worksheet-title-vectors.json contains 18 expected outcomes covering blank/whitespace, 31 UTF-16 code units, surrogate pairs, all seven forbidden punctuation characters, leading/trailing and interior apostrophes, and a control character. A generated tiny Rust test harness directly imports the restored source, checks zero and one-unit grants through completion, and compares each case with an unlimited grant. It has not been compiled or run.

The official managed rustc invocation required a 3584 MB cargo-class reservation and could not be admitted with a 2271 MB shortfall (20261227T140613839Z-90611-jisxra). A documented explicit 768 MB capacity-run route also queued, reporting a 512 MB immediate request and 348 MB short (20261227T140718885Z-92863-llmd4z). Both own requests were cancelled to avoid contending with the active build. The active Node environment has no xlsx or exceljs and the active Python environment has no openpyxl or xlsxwriter (20261227T140538456Z-89225-ty9jcs; 20261227T140543750Z-89366-7rnvkq). No third-party spreadsheet oracle or executed Rust result is claimed.

The signed source has no explicit History reserved-name check. Its appropriateness for the target XLSX contract has not been independently established in this audit; do not infer a production test pass from these prepared vectors.

XlsxWriter 3.2.9 independently accepted the expected outcomes for 14 shared worksheet-title vectors (20261227T142211412Z-34966-eijmuj). This does not execute the restored Rust module or establish the remaining four cases. A further managed Rust harness attempt 20261227T142238452Z-35958-ip2s5k waited more than 71 seconds for capacity and was cancelled to avoid competing with the next production run; the Rust harness was not executed.

At 14:40 the standalone Rust harness compiled under the managed capacity route (20261227T144013772Z-80703-sxrbfg), with one dead-code warning. The generated executable is not a registered tool; its attempted registry execution was refused (20261227T144029474Z-81247-8iqbn5). Therefore no Rust test execution is claimed.

The same standalone harness then executed successfully through the repository’s general `capacity run` test-binary route (`20261227T144121585Z-83296-aapsl1`). Its single Rust test exercised all 18 language-neutral rows with zero, single-unit and unlimited budget. XlsxWriter independently covered the 14 common cases. `worksheet-title-harness.ts` preserves the generator input and regenerates the source from the committed JSON rows, without copying the canonical Rust module.

Regeneration from the retained input succeeded in `20261227T144158025Z-84747-eoehja`. The regenerated test compiled in `20261227T144202912Z-84985-ptdt5j` and passed all 18 cases again in `20261227T144319239Z-87588-r7pnvi`. A standalone test is narrower than the complete Forms native check.
