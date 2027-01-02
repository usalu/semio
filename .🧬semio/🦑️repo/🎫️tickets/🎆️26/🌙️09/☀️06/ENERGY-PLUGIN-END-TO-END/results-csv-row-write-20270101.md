# Direct numeric row writing for Results CSV

Hourly Results CSV writes generated time and number fields directly into the output buffer. This removes the row vector and temporary formatted strings for every data cell. User-authored column names still use the shared quoting and escaping, and row endings, empty cells, units and rounding follow the previous format.

SQLite independently checked the date and three-decimal values on either side of a month boundary. The shared browser acceptance reader also handled the quoted zone name with an embedded line break. Ajv validated the fixture and Rust grammar passed. The focused set passed 6 tests and 40 assertions in `20270101T121948930Z-36602-dr9cfd`. The Results test source closure passed in `20270101T121948932Z-36604-attysg`. A native record-by-record regression is written. Native timing, full export cancellation and candidate browser download are pending.
