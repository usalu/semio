"""🔎 Bounded lookup over already-parsed PDF ToUnicode mappings."""

class Cursor:
    def __init__(self, code, mappings):
        if not 1 <= len(code) <= 4:
            raise ValueError('PDF codes have one to four bytes')
        self.code = int.from_bytes(code, 'big')
        self.mappings = mappings
        self.index = 0
        self.done = False
        self.result = None

    def step(self, admitted=True, cancelled=False):
        if self.done or cancelled or not admitted:
            return
        if self.index == len(self.mappings):
            self.done = True
            return
        mapping = self.mappings[self.index]
        self.index += 1
        if mapping['low'] <= self.code <= mapping['high']:
            text = mapping['text']
            if self.code == mapping['low'] or not text:
                self.result = (text, None)
            else:
                value = ord(text[-1]) + self.code - mapping['low']
                suffix = chr(value) if value <= 0x10ffff and not 0xd800 <= value <= 0xdfff else '\ufffd'
                self.result = (text, suffix)
            self.done = True

    def text(self):
        if self.result is None:
            return None
        text, suffix = self.result
        return text if suffix is None else text[:-1] + suffix
