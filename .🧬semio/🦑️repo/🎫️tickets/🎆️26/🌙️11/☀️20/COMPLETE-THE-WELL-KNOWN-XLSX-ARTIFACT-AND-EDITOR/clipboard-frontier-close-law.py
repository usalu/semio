from itertools import product

def expected(ready,success,pending,packet,authority,empty):
 if ready:return 'success' if success else 'failure'
 if pending:return 'recover' if packet and authority else 'refuse'
 if authority or not empty:return 'refuse'
 if packet:return 'packet'
 return 'source-close'

for ready,success,pending,packet,authority,empty in product([False,True],repeat=6):
 decision=expected(ready,success,pending,packet,authority,empty)
 if ready:assert decision in ('success','failure')
 if pending and not ready:assert decision in ('recover','refuse')
 if packet and not ready and not pending and not authority and empty:assert decision=='packet'
 if decision=='source-close':assert not ready and not pending and not packet and not authority and empty
print('64 frontier close authority combinations passed')
