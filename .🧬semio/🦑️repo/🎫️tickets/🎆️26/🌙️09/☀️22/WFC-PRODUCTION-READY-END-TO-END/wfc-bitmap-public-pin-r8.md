# R8 Bitmap public pin action

The strict R8 English and German Bitmap runs completed Fill, Step, progressive painting, Dismiss retention, Abort and same-extent revision/refill, but Keep Preview did not add the required fourth authored history edit. The dependent authored-pin and output-reload checks therefore failed. The delayed failure snapshot had no visible dialog or Pin history entry, but it was collected after the scenario opened History and does not prove what the click encountered.

The output window declared pin-preview with in_palette false. The actual React window action panel resolves only actions with inPalette and panel eligibility; the output body contains no dedicated pin-preview control. The zero-argument action-panel row invokes onExecute directly in the inspected React code. Thus the scenario’s requested public action row was not exposed; a destructive-confirmation dialog was not established.

The portable output-action roster fixture was updated first to require pin-preview, then the output declaration was changed to use the normal visible bounded action. The existing native output contract checks this exact roster and keeps commit-fill-solve hidden. A fresh descriptor/component is necessary to validate the change; the native contract and browser rerun remain pending. The ticket scenario now records focused window, exact click result, target row visibility/disabled state and bounds, immediate dialogs/buttons and action-correlated host spans while retaining the authored edit and persistent pin checks.

R8 Grid2D completed 86/86 across English and German; the suite continued to Grid3D after Bitmap’s failure.
