import json
from dataclasses import dataclass
@dataclass
class Bank:
 n:int
 allocated:bool=False
 count:int=0
class Owner:
 def __init__(self,source):
  self.source=source;self.banks=[Bank(128),Bank(128),Bank(130)];self.slot=None;self.closing=False
 def check(self,source):
  if self.source!=source:raise ValueError('source')
 def step(self,source,grant):
  self.check(source)
  if not grant:return False
  if self.closing:raise ValueError('closed')
  for b in self.banks:
   if not b.allocated:b.allocated=True;return True
   if b.count<b.n:
    if self.slot is None:self.slot=0
    else:b.count+=1;self.slot=None
    return True
  return False
 def begin(self,source,grant):
  self.check(source)
  if not grant:return False
  self.closing=True;return True
 def close(self,source,grant):
  self.check(source)
  if not grant:return False
  if self.slot is not None:self.slot=None;return True
  for b in reversed(self.banks):
   if b.count:b.count-=1;self.slot=0;return True
   if b.allocated:b.allocated=False;return True
  return False
for cut in [0,1,2,3,100,255,256,257,260,512,770,800]:
 o=Owner((7,13,19));before=repr(o)
 for i in range(cut):o.step((7,13,19),True)
 snapshot=repr(o.__dict__)
 assert not o.step((7,13,19),False) and repr(o.__dict__)==snapshot
 try:o.begin((7,13,20),True);raise AssertionError('foreign issuer accepted')
 except ValueError:pass
 assert repr(o.__dict__)==snapshot
 assert o.begin((7,13,19),True)
 while o.close((7,13,19),True):pass
 assert all(not x.allocated and x.count==0 for x in o.banks) and o.slot is None
print(json.dumps({'cutPoints':12,'result':'ok'}))
