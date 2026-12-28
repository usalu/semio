# Packed CAS reader recovery

Restored the missing reader from four agreeing authorized peers (g1-m01, g1-m07, g1-m20, g1-server), SHA-256 `c9aa1c482101aacabdb106fd81d59fec47cfff641590e95c0a147b5f29182ef3`. Its required install-layout schema was already present. The matching peer regression cohort passed two tests and 14 assertions, including language-neutral vectors compared with the Python oracle and old/new reader generations operating only on temporary stores; receipt `20261227T054930065Z-55143-7bylyp`. No real CAS was touched.
