# Puzzle Taxonomy Order

The warm Puzzle retry failed before compilation because `framework-manifest` input patterns were not lexically ordered. The first live read reproduced the offending order: the projection pattern preceded the package patterns. A concurrent edit reordered the live authoritative taxonomy while the regression was being prepared. The reread showed the package patterns first and the projection pattern last; this task did not edit the taxonomy.

A focused test checks the live taxonomy with both the repository validator and SQLite's independent distinct binary ordering. It passed after the concurrent correction (1 test, 2 assertions). The exact terminal Puzzle producer was restarted under the same one-job and 2,048 MiB limit; its result is pending in the ticket's generated log.
