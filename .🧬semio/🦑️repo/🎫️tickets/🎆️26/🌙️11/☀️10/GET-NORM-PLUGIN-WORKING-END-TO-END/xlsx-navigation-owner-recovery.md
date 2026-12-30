# XLSX navigation owner recovery

The base editor and strict/transitional editors reference `find::job::CellNavigationFactory`, its contract and build functions, and `find::job::parse` / `parse_goto`. The mode references `find::view`. The owner is absent from the live tree.

Searches of the committed XLSX tree and `git log --all -S CellNavigationFactory` found no owner. Replica conflict records contained no XLSX find or navigation path. Searches of the local lost directory, ticket contents, and the mounted rescue directories found no `CellNavigationFactory` implementation.

The existing worksheet lookup cursor operates under original Store read authority and is coupled to retained array input. A complete replacement must preserve source identity, bounded progress, cancellation and retirement; the worksheet-pin one-step retained command does not provide a substitute for a workbook search. The command wire retains distinct Find and GoTo variants and should remain intact.

## Partial replacement and validation

The reconstructed owner uses a bounded one-shot retained command, not the original progressive search. It validates source identity, enforces a 32,768-unit input cap and depth 64 before using the existing worksheet decoder, and caps matches at 1,024 and a conservative 512 KiB serialized-selection budget. Go To uses the separately restored source and merge-anchor owner. These limits and non-resumable execution are material limitations.

A standalone rustc smoke check passed A1 edge cases. The language-neutral valid address fixture agreed with openpyxl 3.1.5; its oracle script is retained alongside the fixture. The workspace compile gate has not completed because the shared XLSX lockfile drifted. `repo limits` reported the base crate over compile-unit limits (4,848 active lines, 306,297 physical source bytes, 37 files).
