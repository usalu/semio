# Editor loading page

The generated host shell hides its body until styling is ready. JSDOM confirmed that this also hid the publisher’s static editor loading panel before scripts ran. The publisher now overrides that visibility for its loading page and supplies the existing English and German JavaScript-required text in noscript while hiding the loading status there.

The regression failed before the change with body visibility hidden. The full site test suite passed 21 tests with `repo tools exec --light bun -- test` (receipt 20261226T154013361Z-66571-upnufg), including independent JSDOM computed-style checks with scripting enabled and disabled.
