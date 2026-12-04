# XLSX retained-insert lifecycle boundary

The ongoing R16 frozen snapshot reported four retained-insert errors: three issuer-checked revision controller close operations were crate-private after their owner moved into worksheet-authority, and the numeric close attempted to construct a return owner with fields private to its moved numeric-decision crate.

The three existing paid `begin_close_owned`, `close_owned` and `retire_owned` methods are now public across that crate boundary, preserving their original issuer, grant, stage, receipt and work checks. The numeric-decision owner now offers `ScalarNumericDecisionReturn::from_stage`, which wraps the original stage with empty successor, modification and other backing fields. The existing caller invokes this constructor only in its already funded close transition. No owned field or other mutation method was newly exposed.

Static checks confirmed one definition of each method and constructor, the issuer checks, the empty constructor state and its caller; `repo limits` found no over-limit issue. No Cargo or signal was issued and the active frozen run was untouched. Fresh compilation and lifecycle tests remain necessary.
