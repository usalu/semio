# Clipboard input locale

The editor clipboard request derives its optional locale from the request UI axes and passes it into the interaction view. The view now stores that exact optional value and exposes it to editor clipboard hooks; an interaction view with no authored locale retains None. No language is selected implicitly.

A neutral CSV fixture covers absent, English and German inputs in the interaction view test. Source inspection confirms the clipboard invocation and new method match. No build or test run was started.
