import sys,re,glob,os
R='/Users/ueli/Documents/semio'; T=sys.argv[1]; D=f'{R}/{T}/🧰️sonnet-lost-work'; G=f'{R}/{T}/🗑️generated/sonnet-lost-work'
def res(f,default='queued under the capacity gate, no result yet (load 6 to 10)'):
    p=f'{G}/{f}'
    if not os.path.exists(p): return default
    lines=[l.rstrip() for l in open(p) if re.match(r'^(✓|✗|  )',l)]
    return '; '.join(l.strip() for l in lines)[:300] if lines else default
head=open(D+'/report-head.md').read(); tail=open(D+'/report-tail.md').read(); tab=open(D+'/restored-table.md').read()
tail=tail.replace('`d816a7e4`-family HEAD','HEAD `f42a9733`').replace('| HEAD | restored from `LOST` (table 2) with','| HEAD `90240461` | `61338bd1` restored from `LOST/1796958996568-000231-g1-server` with').replace('restored from `LOST/1796958996568-000044-g1-server` (see table 2)','`bb9df942` from `LOST/1796958996568-000230-g1-server`')
tail=tail.replace('CHECK-SLOPE',res('check-slope-cantilever-house.out')).replace('CHECK-STACKED',res('check-stacked-box-house.out')).replace('CHECK-STROLLER',res('check-parent-with-stroller.out')).replace('CHECK-STAGE','staged check of the 11-25 files cancelled on the coordinator request (obsolete: lane fable-print-refit redoes both assets)')
tail=tail.replace('the scooter equals commit `9b948fc54a42` `341438d3`','scooter md5 `341438d3` in the same commit')
open(f'{R}/{T}/📝️sonnet-lost-work.md','w').write(head+tab+tail)
