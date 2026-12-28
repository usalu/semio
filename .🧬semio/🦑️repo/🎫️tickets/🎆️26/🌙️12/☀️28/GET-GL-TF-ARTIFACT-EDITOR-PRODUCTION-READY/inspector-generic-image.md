# Inspector generic inline images

The inspector previously ignored embedded image URIs whose data URI media type was generic even when the image declared an image MIME type; scene assembly could display those images. The image and material-slot inspector now decodes such data URIs with the existing glTF decoder and supplies the declared image MIME to the existing thumbnail path. Existing direct image URIs, buffer-view handling and localized captions are preserved.

Node Buffer generated a neutral fixture with base64 and percent-encoded generic URIs. Python independently decoded both and checked their bytes against the expected PNG thumbnail URI. Authored Rust tests exercise the image and slot picture in English and German; Rust syntax parsing passed, native tests remain pending.
