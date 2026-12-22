from pathlib import Path
import json
import numpy as np
import mpmath as mp
mp.mp.dps=60
from scipy.stats import ttest_rel, ttest_ind, f
left=[1,2,3,4];right=[2,3,4,6]
f_tail=lambda x,y: 2*min(f.cdf(np.var(x,ddof=1)/np.var(y,ddof=1),len(x)-1,len(y)-1), f.sf(np.var(x,ddof=1)/np.var(y,ddof=1),len(x)-1,len(y)-1))
cases=[
 ("T.TEST({1,2,3},{2,3,5},2,1)",ttest_rel([1,2,3],[2,3,5]).pvalue),
 ("TTEST({1,2,3,4},{2,3,4,6},2,2)",ttest_ind(left,right,equal_var=True).pvalue),
 ("T.TEST({1,2,3,4},{2,3,4,6},2,3)",ttest_ind(left,right,equal_var=False).pvalue),
 ("T.TEST({1,2,3,4},{2,3,4,6},1,3)",ttest_ind(left,right,equal_var=False).pvalue/2),
 ("T.TEST({1,2,3,4},{2,3,4,6},2.9,1.9)",ttest_rel(left,right).pvalue),
 ("T.TEST({1,\"x\",3,6},{2,99,5,7},2,1)",ttest_rel([1,3,6],[2,5,7]).pvalue),
 ("T.TEST({1,2,3},{2,3,4,6,7},2,3)",ttest_ind([1,2,3],[2,3,4,6,7],equal_var=False).pvalue),
 ("F.TEST({1,2,3,4},{2,3,4,6})",f_tail(left,right)),
 ("FTEST({2,3,4,6},{1,2,3,4})",f_tail(right,left)),
 ("F.TEST({1,2,3},{5,6,7})",1),
]
large_left=[1000000000001,1000000000002,1000000000004,1000000000008]
large_right=[1000000000002,1000000000003,1000000000007,1000000000009]
cases += [("T.TEST({1000000000001,1000000000002,1000000000004,1000000000008},{1000000000002,1000000000003,1000000000007,1000000000009},2,1)", ttest_rel(large_left,large_right).pvalue),
 ("T.TEST({1000000000001,1000000000002,1000000000004,1000000000008},{1000000000002,1000000000003,1000000000007,1000000000009},2,3)", ttest_ind(large_left,large_right,equal_var=False).pvalue),
 ("F.TEST({1E+200,-1E+200},{1,-1})",float(4/mp.pi*mp.atan(mp.mpf(1e-200))))]
errors=[("T.TEST({1,2},{1,2,3},2,1)","#N/A"),("T.TEST({1,1},{2,2},2,2)","#DIV/0!"),("T.TEST({1,2,3},{1,2,3},2,1)","#DIV/0!"),("T.TEST({1,2},{2,3},2,1)","#DIV/0!"),("F.TEST({1,1},{2,3})","#DIV/0!"),("F.TEST({1},{2,3})","#DIV/0!"),("T.TEST({1,2},{2,3},3,1)","#NUM!"),("T.TEST({1,2},{2,3},2,4)","#NUM!")]
fixture={"cases":[{"formula":s,"expected":float(v),"relativeTolerance":2e-12} for s,v in cases],"errors":[{"formula":s,"expected":e} for s,e in errors]}
p=next(Path("✏️s").rglob("🧫️fixtures/📊️distributions.json")).parent/"📊️variance-tests.json";p.write_text(json.dumps(fixture,indent=2)+"\n")
