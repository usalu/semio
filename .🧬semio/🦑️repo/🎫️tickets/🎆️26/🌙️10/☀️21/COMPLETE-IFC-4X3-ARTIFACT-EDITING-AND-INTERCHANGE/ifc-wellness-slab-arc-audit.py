"""📐 Independently measures the first retained composite arc against its authored neighbors."""
import math
center=(31464.843288938,9874.4572469718);direction=(-0.118286262058973,-0.992979536655184);radius=1103.39125887382;trim=math.radians(277.833947872676);previous=(31334.3272613351,8778.8123059905);following=(30361.6340531858,9854.41598179011)
length=math.hypot(*direction);x,y=(v/length for v in direction)
point=lambda t:(center[0]+radius*(x*math.cos(t)-y*math.sin(t)),center[1]+radius*(y*math.cos(t)+x*math.sin(t)))
zero,end=point(0),point(trim)
print({'zero':zero,'trim':end,'previousDistanceMillimetres':math.dist(zero,previous),'followingDistanceMillimetres':math.dist(end,following),'clockwiseDegrees':360-math.degrees(trim),'contextPrecisionMillimetres':0.01})
