# WebGL scene image previews

The active scene-image registry previously used the last duplicate ID within one surface and compared published records using a key that could omit MIME. Conflicting images could therefore display the wrong preview. Scene records now retain an explicit ambiguous entry; identity compares MIME and Base64 bytes, and cached URLs are revoked when a conflict appears. The language-independent ambiguity fixture covers differing bytes, differing MIME and identical duplicates. The tests compare decoded fixture bytes with jsdom/Node and exercise URL lifecycle.

The picture sizing and scene-image tests referenced removed V1 APIs. They now cover the active parser, device limit scaling and object URL registry rather than reinstating old APIs. The separate working-plane fixture failure belongs to the surface task.

Verification: `repo tools exec --light bun -- test` with the scene-images unit, picture unit and scene-images lifecycle test paths: 10 passed, 0 failed, 22 assertions.

The browser verification also passed on Chromium. A decoded red pixel was read before and after a duplicate-ID conflict. During the conflict the registry withheld the URL, revoked the original browser URL, and issued a fresh URL only after the conflict retired. The last publisher's release revoked the replacement URL. Run `20261230T160313823Z-48489-w3bf6y` used the production registry and browser object-URL APIs.
