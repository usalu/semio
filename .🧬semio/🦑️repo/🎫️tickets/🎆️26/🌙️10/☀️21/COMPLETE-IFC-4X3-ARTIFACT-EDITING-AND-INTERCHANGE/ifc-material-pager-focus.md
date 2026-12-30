# Material list page focus

In the authenticated R320 package, activating Next on the real material hierarchy’s paginated test derivative moved the list but left focus on the trailing Next button. A keyboard user had to move backward through the page to reach the new layer rows. The new candidate reuses the material renderer’s existing heading focus on explicit Next or Previous activation. Tab then reaches Back and the new page’s first layer. Back from a layer still returns to the originating page and row.

The 54-layer test derivative is based on the original IFC4 ceiling. The 320 px German browser probe moved between both material pages, checked the first layer after each transition, then reopened another layer and returned to the original row. Both this and the original 390 px case exported their exact native IFC and passed the independent axe audit.

| Evidence | Managed run |
| --- | --- |
| Exact R320 reproduction: focus remains on trailing Next button | `20261230T053852791Z-78324-0cympj` |
| Narrow guarded patch and strict package | `20261230T053932717Z-80337-tvrg79` |
| Both viewport cases, forward and reverse paging, exact source, and zero axe violations | 2 cases, 22 assertions, `20261230T054045086Z-84064-dptkv3` |

This is a ticket-only candidate awaiting composition. [R320 evidence](ifc-r320-release.md)
