# Import attachment inventory

CRBX inventory uses ZIP32 directory names and declared sizes. The E1S member and any position-link metadata, companion, and linked content are verified before the inventory is shown. Other member contents are checked on selection. A selection keeps inventory names, carries verified item IDs, and provides the original path for nested members.

The inventory reserves each original basename before assigning suffixes and tracks the next suffix for each normalized candidate prefix, extension, and suffix width. This preserves current name ordering across selections and prevents repeated scans when thousands of archive paths share a basename. UTF-8 filenames stay within 255 bytes. XML shared-position expansion is capped at 65,535 inventory rows, matching the ZIP32 inventory ceiling, while existing XML payload limits remain in effect. The saved selection retains limits of 64 files, 16 MiB per file, and 32 MiB total.

The shared JSON fixture specifies selected names, paths, and sizes in a 65,535-member ZIP32 archive. The test creates ZIP records and independently reads selected bytes using fflate. It also checks request ordering, progress, pre-extraction validation, and isolation from a damaged unlinked member.
