# Typed List Delta View

The lower mutation-diff owner was missing ListDeltaView, while retained list editing and the OS list-delta tests expected its four borrowed sections. The exact associated types and accessors were independently confirmed in peer source, then restored in the canonical lower owner, whose existing facade reexports its declarations.

The list_delta macro was missing the corresponding generated implementation. The peer macro carried two equivalent copies, so only one implementation was restored locally. The existing delta-view.txt neutral fixture and borrowed-pointer assertions cover all sections. The latest live re-read found one trait and one macro implementation. No Cargo build was started in this lane.

A later live read found two adjacent byte-identical generated implementations (source SHA-256 0a4c47097185d478465fb1ddd07efe9fd69db2b0d68dad3777da2e6bc0e06acc). Only the second was removed; the resulting live source SHA-256 is 4ea1d2765365fcbf70e1abbbee6c9457af5af86cab7a849e36a6ac444d2b038b with one implementation. At inspection, the active focused, broad and app logs had no semio-os-list-delta compile line; the app capture identified this file as churned, so its immutable pin requires separate verification.
