# Earlier IFC property selector publication

The R167 earlier-edition property inspector unconditionally replaced the option list on each render. A 257-row set puts 256 options on the first page. Fifty locked/unlocked control updates caused 50 recorded child-list replacements in independent JSDOM, representing 12,800 option allocations in the tested sequence. The neutral vector is validated with Ajv. The original source reproduced the failure (20261229T114932797Z-44994-7zgdrc).

The candidate retains option nodes while the row collection, page, locale and editing eligibility stay the same. It rebuilds and relabels options when these inputs change. The same 50 control updates produce zero option-list mutations. German localization and paging to the last row still refresh the list, and a lock change still disables the selector (20261229T115012608Z-48900-kz6jb8). This counts DOM mutations. It does not claim a browser timing improvement or a change in import throughput.
