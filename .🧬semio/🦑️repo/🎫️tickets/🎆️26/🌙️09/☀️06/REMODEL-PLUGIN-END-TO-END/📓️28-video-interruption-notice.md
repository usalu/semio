# Video interruption notice

`runMediaFramesV1` delivers individual frames as they are decoded. On a subsequent fault it asks the app to abort only when that action is declared, and the abort can itself fail. The prior interrupted notice nevertheless promised that no frames were kept. The English and German notices now tell the reader to check imported frames before trying again, without asserting an outcome the shell cannot prove.

A neutral fixture supplies both localized messages. The real import test submits one frame, refuses the next with no abort action, and checks the actual resulting notice. It reproduced the old wording mismatch and the media import suite now passes 16/16. A separate React DOM test renders the actual shell TransientNotice for each language and uses Testing Library role/name queries to verify the assertive alert and accessible close control: 2/2. No browser or build was run.

The combined photo-import test configuration also exposed three failures in its separate document-load-effects suite: the unchanged-archive fixture is missing current archive members, and two cancellation tests observed no handler calls. They are outside this notice change and remain unresolved; the parent was notified.
