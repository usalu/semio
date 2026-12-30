# World3dHost picture and rest-pose linkage

The live entry run `20261227T053835004Z-45091-32py42` found missing picture-request and rest-pose modules. The locally retained cuts did not contain those files at their requested paths. The older `abe2661459fa` cut and live checkout shared the authored request parser, single-frame PNG renderer, camera and drawing-context restoration, and one-download-per-request-ID behavior.

The restored R3F picture child calls that renderer and uses the existing anchored Blob download so it can deliver the image without copying the PNG buffer. It follows the live host's loading, failure, and cancellation contract. The rest-pose leaf supplies localized text to the existing host notice. Rig parsing, node transforms, playback, and staging retain their prior implementations.

The focused picture and rest-pose tests passed 7 tests and 22 assertions in `20261227T054200422Z-12817-gio0p1`. The picture suite uses Three.js to check that the source scene, renderer size, clear alpha and camera projection are restored after capture. The existing rig stage suite could not start because its separate `🎞️rig.json` fixture is missing (`20261227T054130738Z-1382-8k6vlm`). No production build was started for these seams.
