# FEM dev availability

The FEM React editor previews are live on loopback. Playwright loaded the authored Demo in both dimensions, and both hosts returned HTTP 200 on the current availability check.

- [FEM 2D](http://127.0.0.1:6248/?plugin=fem2d&role=editor)
- [FEM 3D](http://127.0.0.1:6249/?plugin=fem3d&role=editor)

The previews serve the previously verified local component core. The fresh component is still linking as of the availability check.

The canonical FEM 3D browser command is running in a separate process.

~~~powershell
repo './📜️script.ts' dev playground fem3d react prototype
~~~

The process passed memory admission. A canonical server URL has yet to be verified. The bare command routes through the installed launcher and is refused as an unknown command. The root script route is the successful dispatch.

The last browser sweep found a 2D Dead Load return that stayed Pending for the check window. An independent 3D geometry replay measured a changed Live deformation and then observed the Dead caption with the Live geometry still present at the end of the bounded return check. These issues remain open while the previews are available.
