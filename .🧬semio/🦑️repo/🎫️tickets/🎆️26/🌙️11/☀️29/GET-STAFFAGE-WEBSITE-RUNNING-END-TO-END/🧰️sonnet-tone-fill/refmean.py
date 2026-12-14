"""[DEBUG] Mean ink of a PDF page rendered by pdfium at 20 px/mm and the ink of the centre 10 x 10 mm."""
import sys, pypdfium2 as pdfium, numpy as np
for f in sys.argv[1:]:
    img = np.asarray(pdfium.PdfDocument(f)[0].render(scale=20*25.4/72).to_pil().convert("L"), dtype=float)/255
    h,w = img.shape
    print(f.split("/")[-1], img.shape, "mean ink", round(1-img.mean(),4), "centre ink", round(1-img[h//2-100:h//2+100, w//2-100:w//2+100].mean(),4))
