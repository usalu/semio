# GROUPBY bounded subset

The shaped evaluator supports one unblank text/numeric grouping column and one numeric values column with the eta-reduced SUM, COUNT, AVERAGE, MIN or MAX functions. Header and total arguments must explicitly be zero. Sort columns 1 and 2, ascending and descending, are supported. Filters, custom lambdas, blanks, multiple columns and totals return unsupported. [Microsoft documents the argument meanings](https://support.microsoft.com/en-gb/excel/functions/groupby-function).

Pandas independently matched six language-neutral grouped result matrices. An isolated Rust harness tested the real child module against a mocked shape context; the integrated evaluator, formula dependency traversal and retained spill behavior require coordinated native tests.
