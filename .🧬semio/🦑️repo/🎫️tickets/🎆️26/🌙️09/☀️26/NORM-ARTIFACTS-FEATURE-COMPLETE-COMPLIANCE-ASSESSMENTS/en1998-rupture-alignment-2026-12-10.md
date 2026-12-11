# EN 1998-4 Ground Rupture Alignment

The [English 2006 edition §6.6(10)](https://phd.eng.br/wp-content/uploads/2014/12/en.1998.4.2006.pdf#page=44) covers potential ground-rupture areas: relatively straight pipeline sections, avoidance of sharp changes in direction and elevation, and avoiding field bends, elbows and flanges that can anchor the pipeline to the ground to the extent possible. The [IMANOR national adoption](https://www.imanor.gov.ma/wp-content/uploads/2021/06/10.0.068-EN-1998-4.pdf#page=38) corroborates the substance. Its French text repeats paragraph (5) and numbers the equivalent passage (9); the English edition determines the reference.

C98-28 captures explicit applicability and separate project evidence for route and fittings, reports information, warnings or unverified evidence only, and is traced by ST-10. New cases leave all evidence unconfirmed. Existing C98-22 remains scoped to protection extents, and ST-03 remains open for site response, capacity, and other crossing design measures.

The neutral TSV cases passed an independent SQLite query and the extracted production Rust evaluator using `verify-en1998-rupture-alignment.py`. The repo test-file operation and repo tool execution did not return promptly; the extracted Rust was compiled directly as a fallback.

The ordinary EN 1998 editor catalogue now uses the shared editable case browser and trace actions. ST-10 supplies a direct Add action for C98-28, and the case browser lists the same entry. The properties window uses the same catalogue to edit the case fields. The route and trace wiring have a focused Rust test; the full editor suite remains unrun because the repository runner stalled.
