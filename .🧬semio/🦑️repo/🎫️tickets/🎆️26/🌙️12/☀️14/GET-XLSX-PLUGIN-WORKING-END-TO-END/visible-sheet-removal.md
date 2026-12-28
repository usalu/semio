# Last visible worksheet

The shared workbook command previously counted hidden sheets when deciding whether deletion was safe. Removing the only visible sheet could leave a workbook with no visible sheet. The workbook projection now reads `state`, treating an omitted state as visible and refusing unknown values. The shared remove command refuses a deletion unless another visible sheet remains, with an English and German notice.

The seven-case neutral fixture covers omitted and explicit visible states, hidden and very-hidden sheets, an already fully hidden workbook, an unknown state, removing a hidden sheet, and ordinary removal. Its JSON parses successfully. The editor law uses Calamine to read the resulting valid workbook cases. The targeted `repo test-rust` request waited on local capacity and was cancelled without a result; compilation and the Calamine law remain unverified.
