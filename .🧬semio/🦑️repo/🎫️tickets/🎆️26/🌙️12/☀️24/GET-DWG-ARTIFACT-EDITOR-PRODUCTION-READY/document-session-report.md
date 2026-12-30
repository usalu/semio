# Drawing session isolation

Two mounted artifacts can contain identical DWG bytes and identical native GUIDs. Editor commands and render passes now include the host envelope ID when recognizing a document change. A different drawing clears the old selection and resets the document-specific view state. An export uses model space when the session still points to a different drawing. The host render path supplies its live store envelope ID and retained commands supply the ID from their operation.

The shared CSV fixture covers identical native content reopened under the same and a different envelope. SQLite independently checked both expected transition results. The native test checks the camera and selection through the real command entry point. Repo routed it to the editor library as session 18535, which has yet to complete.
