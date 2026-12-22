# Worksheet calendar calculation

The projected workbook now carries the declared 1900 or 1904 system. Construction writes workbookPr, projection reads it, and calculation invalidates caches when the system changes. The model workbook inference owns serial decoding and the number-format display reuses it, including the 1900 phantom leap day.

TIME, HOUR, MINUTE, SECOND, numeric DAYS, DATE, YEAR, MONTH and DAY have language-neutral fixture coverage. Independent formulas 1.3.4 passed 11 numeric time cases and 7 1900 calendar cases; openpyxl confirmed two 1904 serials. Native Rust tests are coordinated separately. EDATE and EOMONTH are supported for numeric dates except 1900 serials below 61; text date parsing remains unsupported. Openpyxl confirmed the leap-month fixture serials.
