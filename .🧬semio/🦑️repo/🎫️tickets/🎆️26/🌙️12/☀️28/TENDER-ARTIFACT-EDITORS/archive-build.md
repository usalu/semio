# Archive inspection build repair

The archive maintenance ladder calls an inspection-specific member ingress and selects an inspection intent, but document media lacked both APIs. The store already offers `MemberOpenRequest::for_inspection`, which requires complete member history. The archive loader now carries this flag into the existing member admission path while retaining replacement authority and leaving ordinary restore, merge, and copy requests unchanged. The shared intent fixture now checks that inspection never aliases either merge selector, and its previously unlinked Rust harness is enabled.

The parent task is running the cached Cargo check. This change alone does not establish end-to-end inspection behavior.

The cached check advanced to runtime exchange and exposed a missing inspection dispatch arm. The existing archive command handler already recognizes inspection and calls the dedicated inspection operation; the exchange now routes the command there. The parent is retrying the check.
