# Point-cloud placement size

Sourcing’s `ObjectScene::push` publishes a URL PLY point record. Its geometry scale already composed the scene scale and representation placement scale, but its point-size value composed only the scene scale. Changing a representation’s scale would therefore change point positions without changing the declared point-sprite size. The producer now applies both scale factors exactly once. Position, rotation, URL and existing scene ownership are unchanged.

The neutral fixture covers both enlargement and reduction with a translated scene and representation. A scene-library Rust law checks the actual published position, rotation, geometry scale and size. An independent Three.js world-matrix check matched both fixture cases, and the installed Three.js points shader was inspected: it sets point size from the material uniform and applies viewport/depth attenuation, without applying the model’s geometric scale to that uniform.

The React URL PLY owner is being handled separately; this producer correction does not claim that URL point clouds currently render or pick. Rust testing is deferred to the coordinator’s queued native run, and the scene source-budget census was requested.
