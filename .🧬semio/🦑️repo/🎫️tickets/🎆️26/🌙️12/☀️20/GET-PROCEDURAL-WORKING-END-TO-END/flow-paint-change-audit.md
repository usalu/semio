# Flow paint-change API audit

Procedural preview-eval calls `tick_cold_with_paint_change` but current FlowEvalSession provider declares no such method or feature gate. Existing `tick_cold_with_seeds` returns only more-work; `repaint` computes and replaces painted evaluation text without returning whether it changed. The change flag must compare old and new painted text, independent of remaining work.

Verified peer reads `20261220T115552289Z-87273-fx75wx` and `20261220T115552289Z-87274-f5nmkf`: m03 and m16 match live provider SHA `ce30f8a9fcd65dfa3d359becae9d89eddfa6fa142d82232a367a907febd9fc74` and caller SHA `8fd3f4bc09bb6e67956f9744ab278063bac7945761bd2dfae1d45059eca36aa9`; both lack the method. Referenced older paths `70a56c87cfe7` and `49057d1cb8cd` were unavailable for this source path. No code was changed or compiled.
