# Imported annotation color in the object inspector

The object inspector now uses the same DeviceGray, DeviceRGB and DeviceCMYK preview conversion as the synthesized annotation painter. The old inspector projected gray `/C [0.5]` as red with empty green and blue, and carried those incorrect companions into a channel edit. The inspector now supplies all three preview channels, so editing one channel retains the other two. The CMYK channel labels explicitly say that editing converts to RGB in English and German. Merely inspecting a color leaves the stored array intact.

The product authoring test covers imported gray, RGB, CMYK and an empty color with values, bindings, labels and the actual style action. The extracted mounted conversion and field functions passed pinned Rust's type query against all four neutral cases. The compiler parsed the four changed Rust sources. The independent pypdf and PyMuPDF controls read the authored color arrays and distinguished neutral gray from the previous yellowish result in rendered pixels. CMYK preview values use the existing painter model. The probe does not establish identical profile behavior across readers.

The full product test and current browser journey are pending build admission. An authored annotation appearance stream can govern visible painting independently of annotation metadata.

[Reader evidence](ANNOTATION-COLOR-READER-WITNESS.md) · [Detached source check](annotation-colour-native-check.cjs)
