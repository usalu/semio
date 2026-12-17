import json
from dataclasses import dataclass
@dataclass(frozen=True)
class Route:
 packet:int
 source:tuple
 issuer:int
 dispatch:int
 body:int
 demand:int
 work:int
class Authority:
 def __init__(self,route):self.route=route;self.state='idle';self.receives=0;self.recovers=0;self.reply=None
 def invoke(self,route,recover,answer=None):
  if route!=self.route:raise ValueError('changed original route')
  if self.state=='idle' and not recover:self.receives+=1;self.state='pending';return 'pending'
  if self.state=='pending' and recover:
   self.recovers+=1
   if answer is None:return 'pending'
   self.reply=answer;self.state='recorded';return 'recorded'
  raise ValueError('duplicate or invalid invocation')
route=Route(3,(1,2,3,4),7,9,16,24,2)
a=Authority(route)
assert a.invoke(route,False)=='pending'
for changes in [dict(packet=4),dict(source=(1,2,3,5)),dict(issuer=8),dict(dispatch=10),dict(body=17),dict(demand=25),dict(work=3)]:
 bad=Route(**{**route.__dict__,**changes})
 try:a.invoke(bad,True);raise AssertionError('changed route accepted')
 except ValueError:pass
assert a.state=='pending' and (a.receives,a.recovers)==(1,0)
assert a.invoke(route,True)=='pending'
error=object()
assert a.invoke(route,True,error)=='recorded' and a.reply is error
try:a.invoke(route,False);raise AssertionError('replayed')
except ValueError:pass
print(json.dumps({'substitutions':7,'receives':a.receives,'recoveries':a.recovers,'exactFailureHeld':a.reply is error}))
