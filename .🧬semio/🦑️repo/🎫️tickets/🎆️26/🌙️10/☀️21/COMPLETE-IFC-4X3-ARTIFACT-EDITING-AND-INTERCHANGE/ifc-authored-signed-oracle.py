from fractions import Fraction as F
z=[F(-1),F(-3,10),F(2,5),F(1)]
for sy in (1,-1):
 for sz in (1,-1):
  d=[3*(z[i+1]-z[i])*sz for i in range(3)]
  v=[3*sy]*4
  assert min(abs(x) for x in d)==F(9,5)
  assert min(abs(x) for x in v)==3
  for i in range(101):
   t=F(i,100)
   du=sum([d[0]*(1-t)**2,2*d[1]*t*(1-t),d[2]*t*t])
   assert du*sz>=F(9,5) and v[0]*sy==3
print("Four signed exact Bernstein cases passed")
