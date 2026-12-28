# Dock tab and handle semantics

The dock's visual groups held Focus, Close and a pointer grip inside the tablist, causing axe required-child violations. The list now owns only its tab buttons through `aria-owns`; the action controls remain separate and named. The grip receives a named image role by default, while supplied drag attributes can override its role. Its pointer handlers are unchanged.

The focused `drag.test.tsx` regression passed with `repo tools exec --light vitest` and jsdom: it checks ownership order, arrow and Enter behavior, Focus/Close and pointer callbacks, and the affected axe rules. `dock-aria-oracle.ts` independently passed axe-core in Chromium and checked that Chromium's accessibility tree contains the owned tabs in A/B order. These checks cover source and an independent pattern; the staged Pages component must be rebuilt and scanned to verify the delivered markup. The general repository test-file request was cancelled after waiting.
