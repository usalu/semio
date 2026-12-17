import json
from dataclasses import dataclass
@dataclass
class Envelope:
 child:object
 producer:object
 work:object
 receipt:object
class Owner:
 def __init__(self):self.frame=None;self.outcome=None;self.failure=None;self.binding=None;self.metadata=True
 def bind(self,source,allowed):
  if source!=7:raise ValueError('source')
  if allowed:self.binding=source
 def transfer(self,source,allowed):
  if self.binding!=source:raise ValueError('source')
  if allowed:self.outcome,self.frame=self.frame,None
 def canonical(self,source,allowed):
  if self.binding!=source:raise ValueError('source')
  if allowed:self.failure,self.outcome=self.outcome,None
 def clear(self,source,allowed,busy):
  if self.binding!=source or busy or self.failure is None:raise ValueError('metadata')
  if allowed:self.metadata=False
 def handback(self,source,allowed):
  if self.binding!=source or self.metadata:raise ValueError('custody')
  if not allowed:return None
  result,self.failure=self.failure,None;self.binding=None;return result
parts=[object() for _ in range(4)]
a=Owner();a.frame=Envelope(*parts)
a.bind(7,False);assert a.binding is None
a.bind(7,True)
try:a.transfer(8,True);raise AssertionError('foreign source')
except ValueError:pass
a.transfer(7,False);assert a.frame is not None
a.transfer(7,True);a.canonical(7,False);assert a.failure is None
a.canonical(7,True)
try:a.clear(7,True,True);raise AssertionError('live action')
except ValueError:pass
a.clear(7,True,False);assert a.handback(7,False) is None
out=a.handback(7,True)
assert [out.child,out.producer,out.work,out.receipt]==parts
print(json.dumps({'exactCauses':4,'denials':4,'foreignSourceRejected':True,'activeActionRejected':True}))
