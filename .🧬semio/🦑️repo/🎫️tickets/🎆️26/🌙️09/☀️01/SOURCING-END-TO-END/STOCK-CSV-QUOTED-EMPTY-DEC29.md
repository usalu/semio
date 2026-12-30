# Stock CSV final quoted-empty record

The active stock transfer schema contains both the eager `csv_parse` and the bounded borrowed `CsvReadCursor` used by `StockCsvRows`. Each dropped a final record containing only `""`, because an explicitly quoted empty cell had no decoded characters and the EOF check treated it as no record. Both readers now remember the quoted field was started, reset that marker at boundaries, and emit the final empty cell and record at EOF. The borrowed reader still yields one character or boundary per step and its paid wrapper quotes the updated cursor size.

Three language-neutral cases were added to the existing transfer fixture: sole quoted-empty record, final quoted-empty record after a header, and the CRLF control. The existing Rust `records_and_tables_follow_the_fixture` law checks the eager parser against each fixture row; `borrowed_csv_reader_matches_the_existing_fixture_and_parser` checks the borrowed reader, re-decoded spans, boundaries and exact eager results. These Rust laws were not executed because the native build lane is occupied.

The independent `d3-dsv` oracle consumed those same fixture rows under Bun: 3 passed. This is a parser correctness prerequisite only; the retained import publication path and full Stock CSV browser route remain incomplete.
