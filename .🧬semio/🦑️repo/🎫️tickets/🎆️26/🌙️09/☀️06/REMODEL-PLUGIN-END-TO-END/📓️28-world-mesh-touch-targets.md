# World mesh loading touch targets

The mounted `World3dHost` renders `WorldMeshLoadingPane` for active mesh loading. Its cancel, resume, and retry buttons lacked a coarse-pointer minimum size, leaving their text-sized targets difficult to use on touch screens. All three now use the same existing coarse-pointer 44 px minimum height and width utilities used elsewhere in the renderer; fine-pointer layout is unchanged.

A neutral English/German fixture and Testing Library DOM regression render the real pane with its real loading owner, find all three actions by localized accessible name, assert the responsive sizing classes, and exercise cancel, resume, and retry including reset and restart. Both locale cases failed before the change and pass afterward. This is a DOM/class and behavior check; no touch-device layout measurement was performed.
