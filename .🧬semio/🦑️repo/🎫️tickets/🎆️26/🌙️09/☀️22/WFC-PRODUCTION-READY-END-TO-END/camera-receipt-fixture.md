# Camera receipt fixture

The missing neutral fixture was absent on g1-m21 and g1-m22, so it was authored from the existing receipt contract. It covers live orthographic zoom, retained perspective zoom and its absent-value default. The existing test passed five assertions. An independent check compared orthographic values to Three projection-matrix scale and perspective values to the retained input/default. No graph or native build was started.
