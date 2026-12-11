# Signed Reader After Canvas Loan

The actual ReservationOriginalReads and Store canvas-original worker integration now exercises a direct Canvas borrower followed by a signed Package reader. Signed open stays pending and issues no second Hub open until Canvas cancellation receives its real terminal. The worker then opens a distinct signed loan, delivers the expected bytes and waits for its own close terminal.

All six signed reader cases passed in 20261211T000214172Z-81720-giq5kh. The neutral receipt tags matched SQLite in 20261211T000214171Z-81719-g6fouf. Hub wire and session were mocked; no product source was changed in this test and no live Hub or browser journey was run.
