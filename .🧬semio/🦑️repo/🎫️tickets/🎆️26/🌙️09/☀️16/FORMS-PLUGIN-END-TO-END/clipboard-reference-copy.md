# Forms clipboard reference remapping

Duplicating a multi-page selection generated and applied the new question IDs one page at a time. A copied reference to a later copied question kept the original ID. Inserted answers in copied text also kept their original IDs. Both behaviors applied to the clipboard planner and the first also affected multi-page pasted fragments.

Both implementations now allocate all question identities before rewriting references and keep the original insertion order and event batch. Conditions, computed expressions, page titles/descriptions, and question labels/descriptions/text are remapped through the existing reference syntax. A reference to a question outside the copied fragment retains its source identity. The normal respondent rules still determine whether the referenced answer is in scope at runtime.

The neutral vectors cover multi-page duplication and pasted pages plus loose questions. The TypeScript suite checks exact mutations and independently applies them with fast-json-patch. Both vectors failed before the fix (20261228T142631815Z-29152-526p65). The combined edit, piping, and reference suites passed 26 tests with 2,075 assertions (20261228T142825210Z-41509-ctbwnl). The new native test uses the same vectors. Its compiler and browser execution are pending.

Independent Rust grammar and TypeScript parser checks passed on all changed implementation and native test files (20261228T142916326Z-46330-9epnsk).
