from io import BytesIO
import pymupdf
from pypdf import PdfReader

with pymupdf.open() as one:
    page = one.new_page()
    page.insert_text((72,72), 'Only page')
    original = one.tobytes()
    assert len(PdfReader(BytesIO(original), strict=True).pages) == 1
    one.delete_page(0)
    assert len(one) == 0
    try:
        one.tobytes()
    except ValueError as error:
        assert 'zero pages' in str(error)
    else:
        raise AssertionError('PyMuPDF saved a zero-page document')
with pymupdf.open() as two:
    two.new_page().insert_text((72,72), 'First')
    two.new_page().insert_text((72,72), 'Second')
    two.delete_page(0)
    saved = two.tobytes()
    assert len(two) == 1 and len(PdfReader(BytesIO(saved), strict=True).pages) == 1
    assert 'Second' in PdfReader(BytesIO(saved), strict=True).pages[0].extract_text()
print('PyMuPDF refuses saving zero pages; both readers agree on retained one-page results')
