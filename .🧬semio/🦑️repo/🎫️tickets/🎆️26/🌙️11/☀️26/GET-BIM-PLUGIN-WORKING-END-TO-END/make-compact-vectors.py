import json
from pathlib import Path
p=Path(__file__).parent
nonce='a'*32
def receipt(rows):return {'version':1,'kind':'semio.cache.idle-compaction-result','nonce':nonce,'entries':rows}
def row(result,scope='image',before=None,after=None,image='rust'):
 out={'image':image,'scope':scope,'result':result}
 if before is not None:out.update(beforeBytes=before,afterBytes=after)
 return out
base={'nonce':nonce,'image':'rust','rawBytes':2000,'usefulBytes':100,'exitCode':0,'termination':None}
items=[('lease-timeout',receipt([row('busy')]),{},'futile',0),('real-reclaim',receipt([row('compacted',before=900,after=500)]),{},'reclaimed',400),('tiny-result',receipt([row('compacted',before=900,after=850)]),{},'futile',50),('missing',None,{},'failed',0),('sharded-aggregate',receipt([row('compacted','partition',900,500)]),{},'failed',0),('other-image',receipt([row('compacted',before=900,after=500,image='graph')]),{},'failed',0),('duplicate',receipt([row('busy'),row('busy')]),{},'failed',0),('wrong-nonce',receipt([row('busy')]),{'nonce':'b'*32},'failed',0),('nonzero',receipt([row('compacted',before=900,after=500)]),{'exitCode':1},'failed',0),('cancelled',receipt([row('compacted',before=900,after=500)]),{'termination':'cancelled'},'cancelled',0),('escalated',None,{'termination':'escalated'},'escalated',0),('no-op',receipt([row('not-due')]),{},'futile',0)]
(p/'compact-attribution-vectors.json').write_text(json.dumps([{'name':name,'input':{**base,**override,'receipt':value},'expected':{'outcome':outcome,'rawBytes':2000,'attributedBytes':amount}} for name,value,override,outcome,amount in items],indent=2)+'\n')
