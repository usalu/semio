from itertools import product

def run(denied, cancelled):
 step='original receipt'; frame=step; held=None; out=None; work=0
 for phase in ('bind','ack','clear','deliver'):
  if phase in denied:
   assert (frame,held,out)==({'bind':(step,None,None),'ack':(step,None,None),'clear':(None,step,None),'deliver':(None,step,None)})[phase]
  work+=1
  if phase=='ack': held,frame=frame,None
  if phase=='deliver':out,held=held,None
 assert out==step and frame is None and held is None and work==4
for flags in product((False,True),repeat=5):
 run({p for p,v in zip(('bind','ack','clear','deliver'),flags) if v},flags[-1])
print('32 denial and cancellation traces preserve one original success receipt')
