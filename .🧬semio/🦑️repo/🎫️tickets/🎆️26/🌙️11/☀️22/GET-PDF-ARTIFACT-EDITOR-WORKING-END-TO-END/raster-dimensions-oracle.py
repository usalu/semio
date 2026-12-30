import json, math
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path
rows=json.loads(Path(__file__).with_name("raster-dimensions-cases.json").read_text())["cases"]
for bits in (32,64):
    for row in rows:
        frame=[float(v) for v in row["frame"]]; edge=float(row["edge"])
        result=None
        if all(math.isfinite(v) for v in frame+[edge]) and frame[2]>0 and frame[3]>0 and edge>0:
            scale=edge/max(frame[2],frame[3],1.0)
            dims=[]
            for n in frame[2:]:
                value=n*scale
                if not math.isfinite(value): break
                dims.append(max(1,int(Decimal.from_float(value).to_integral_value(rounding=ROUND_HALF_UP))))
            if len(dims)==2 and all(d<=0xffffffff for d in dims) and dims[0]*dims[1] <= (1<<bits)-1 and dims[0]*dims[1]*24 <= (1<<(bits-1))-1 and scale>0 and math.isfinite(scale) and all(math.isfinite(d/n) for d,n in zip(dims,frame[2:])):
                result=dims
        expected=row.get("dimensions"+str(bits),row["dimensions"])
        assert result==expected,(bits,row["name"],result,expected)
        if result is not None: assert result[0]*result[1]==row["pixels"]
    print(f"target{bits}: {len(rows)} geometry cases passed")
