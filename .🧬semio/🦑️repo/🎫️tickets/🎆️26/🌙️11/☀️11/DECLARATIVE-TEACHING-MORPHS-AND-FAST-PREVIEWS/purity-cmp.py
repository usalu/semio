"""🔎 Ticket-local probe: crop and amplify the difference of two frames (args: a.png b.png out.png)."""
import sys
import numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("RGB")).astype(int); b = np.asarray(Image.open(sys.argv[2]).convert("RGB")).astype(int)
z = np.abs(a - b).max(axis=2); ys, xs = np.nonzero(z)
print("RESULT shape", a.shape, "rows", ys.min(), ys.max(), "cols", xs.min(), xs.max(), "count", len(ys))
Image.fromarray(np.concatenate([a, b, np.repeat(np.clip(z * 8, 0, 255)[:, :, None], 3, axis=2)], axis=0).astype("uint8")).save(sys.argv[3])
