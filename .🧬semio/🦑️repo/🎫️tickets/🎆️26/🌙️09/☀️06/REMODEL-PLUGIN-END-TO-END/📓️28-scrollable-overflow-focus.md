# Scrollable overflow focus

Both Scrollable and SharedBorderRow import `useOverflowTabStop` from the shared focus owner; the missing export prevented the host-effects suite from loading. The restored hook makes an overflowing viewport keyboard-focusable on its configured axis, preserves explicit tab order, follows viewport and child resizing and content changes, and disconnects observers on retirement.

The focused DOM test first failed on the missing function, then passed with the restored hook. It checks overflow on both axes, changes in overflow and explicit tab indices including the transition from automatic to explicit zero. This is a controlled DOM test; it does not claim a full browser or host-effects suite pass.
