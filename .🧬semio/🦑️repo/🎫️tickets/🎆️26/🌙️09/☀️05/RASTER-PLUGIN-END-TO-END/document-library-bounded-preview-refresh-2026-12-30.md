# Document Library refresh bounds

These changes affect the Browser Document Library used by Raster and the other OS editors. They are live frontend changes after the c07 native snapshot.

| Operation | Bound and visible result |
| --- | --- |
| Visible thumbnail | Two parallel reads per visibility session. A burst fills one trailing slot and only its current result may replace the object URL. Leaving visibility invalidates work and releases the owned URL. |
| Presence | One read in flight and one trailing request. The older response is discarded and cleanup clears the trailing request. |
| Kept and deleted lists | One pair of reads and one trailing refresh. Both reads settle before the retry starts, including when either read rejects. Only the current pair can replace the rows or mark storage unreadable. |
| Protected deletion | The unavailable-lock result uses the existing localized deletion-protection message. A successful protected delete focuses Undo. |

The initial configured component run found six failures, including three presence reads and eleven thumbnail reads on their respective bursts (20261230T010346143Z-27819-9vw7tz). The focused thumbnail and presence tests passed (20261230T010753533Z-41437-21e03v). The four deletion tests passed (20261230T010549169Z-34761-o8ii2o).

For the ten-change neutral fixture, the original code submitted 22 individual list reads (20261230T010845283Z-44323-ds1tm8). An independent SQLite implementation selects only revisions 0 and 10 and accepts only 10 (20261230T010923459Z-46297-acz75l). The first bounded implementation retried early after a single rejection (20261230T010939694Z-47211-hjfunc); settling the pair closes that path.

Both Document Library component suites pass 40/40 with the rejection regression included (20261230T010956745Z-48119-nibz7o). The standalone two-tab Chromium admission is separate.

The simultaneously synchronized backup feature initially called a removed raw creation method through its test setup (20261230T012253664Z-2353-1swwjx). Its fixture now creates and saves under real Store generation custody. A stored archive with its images, partial archived recovery when an image is unavailable, and safe absent-document refusal passed (20261230T012319334Z-4964-odqqb3). The production backup reader now uses a shared deadline and at most four concurrent image reads. The neutral 11-image test previously observed all 11 at once (20261230T012542533Z-17791-zo6ec2). Independent SQLite turns are 4, 4 and 3 (20261230T012615582Z-21560-4hdigj). All three configured component suites passed 44/44 with this change (20261230T012615587Z-21559-k23ts9).

The coherent three-suite run passed 45/45 after adding a second deadline law: with every image stalled, it still writes the archive, reports incomplete output and starts no more than the first four image reads (20261230T012959893Z-33382-6fkikb).
