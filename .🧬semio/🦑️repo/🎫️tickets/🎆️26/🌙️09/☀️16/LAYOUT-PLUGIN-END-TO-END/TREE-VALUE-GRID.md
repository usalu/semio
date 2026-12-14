# Tree Value Grid

The property row renders two grid children: label and value/control. Its grid had an empty third `max-content` track and forced the value track to 60% even for short content. The value track now uses the existing token floor and a `max-content` maximum, matching the owned component test, and the unused third track is removed. Accessibility markup is untouched.

The previously run component suite reported 84 passes and one failure at the value-grid assertion; the focused suite has not been rerun while the central native build holds capacity. CSS `max-content` can exceed 60% for intrinsically wide controls; the existing value-cell clipping remains in place.
