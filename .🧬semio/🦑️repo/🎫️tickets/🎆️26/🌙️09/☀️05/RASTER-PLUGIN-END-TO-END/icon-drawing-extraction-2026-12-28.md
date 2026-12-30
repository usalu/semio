# Shared icon drawing extraction

The missing shared drawing module was recovered from the previous B PDF exporter’s inline SVG reader, numeric/color parsing and M/L/Q/Z path processing. The live PDF exporter already used this extracted interface; the module also supplies the DXF owner’s shared input. It validates balanced markup, dimensions, supported path commands and finite inputs, and rejects malformed tokens and out-of-range RGB. It retains millimetres and viewBox separately for exporters.

The existing neutral PDF fixtures were red on the missing import in run `20261228T201740825Z-15979-nplmky`. A new neutral drawing fixture covers supported steps, colors and malformed input. The focused run `20261228T202242011Z-25956-2cg6tb` passed 45 tests in 10 matched files; the glob also found duplicated local source copies. The existing PDF suite reads generated output through independent pdf.js. No browser, Cargo, frozen B, or DXF source was changed.
