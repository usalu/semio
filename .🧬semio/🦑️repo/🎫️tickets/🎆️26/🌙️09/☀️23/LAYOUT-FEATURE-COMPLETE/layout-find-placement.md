# Placed story indexing for Find

Find now indexes local text frames and the first matching definition of each referenced parent page once. Story order and per-story match order are preserved. The replacement preview borrows the updated content.

The shared fixture covers repeated parent use, a missing parent reference, duplicate parent definitions, unplaced stories, local frames and inherited frames. An independent SQLite query compares the eligible story IDs with the extracted Rust implementation.

- Red `20261228T094438951Z-39143-26qms5` returned the expected hits with seven placement scans.
- Green `20261228T094750404Z-46411-ew5e0u` returned five hits from four stories with zero repeated scans.
- Remembered Find and Replace regression `20261228T094750388Z-46410-dmacv2` passed five cases and eight edits.
- Layout diff check `20261228T094804760Z-46924-cbfjgu` passed.

The mounted Rust command test remains unrun. The active Pages proof predates this live source change.
