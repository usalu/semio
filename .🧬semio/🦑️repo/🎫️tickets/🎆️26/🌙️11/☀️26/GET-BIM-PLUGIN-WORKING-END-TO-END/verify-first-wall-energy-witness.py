from pathlib import Path
import json
from shapely.geometry import LineString, Point, Polygon

ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model=json.loads(Path(source).read_text())
wall=model["walls"]["w-a-east"]
layers=model["wall_types"][wall["wall_type"]]["layers"]
thickness=sum(layer["thickness"] for layer in layers)
assert thickness==0.34 and all(layer["thickness"]>0 and model["materials"][layer["material"]]["conductivity"]>0 for layer in layers)
axis=wall["axis"]["Line"]
segment=LineString([(axis["start"]["x"],axis["start"]["y"]),(axis["end"]["x"],axis["end"]["y"])])
footprint=segment.buffer(thickness/2, cap_style=2)
room=Polygon([(0.17,7.83),(0.17,0.17),(9.83,0.17),(9.83,7.83)])
length=7.66
count=int(__import__("math").ceil(length/0.5))
t=(count//2+0.5)/count
point=(9.83,0.17+length*t)
probe=(point[0]+0.002,point[1])
far=(point[0]+thickness+0.002,point[1])
assert footprint.contains(Point(probe)) and not room.covers(Point(far))
print("w-a-east sample",count,point,probe,far)
