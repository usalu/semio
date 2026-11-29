# App navbar

Drawing uses the common React ShellHost app navbar. Its center previously placed the title and two status chips inside a spaced flex container, then added a second gap between the group, the example picker and the role switch. The two status chips each painted a separate frame. The same producer supplies the app navbar for the other editor and viewer surfaces hosted by ShellHost.

The desktop and mobile navbars now share a frameless row. The role toggle carries the selected role and omits the matching Edit or View label. The desktop example picker and any distinct mode controls share the same row. See navbar-surface-role.md for the final states and second-shell-browser-verification.md for the browser checks.
