# Snapshot publication recovery

An update to an established base now persists an update intent before the first physical change. A lane similarly clears its generation pin and marks the manifest open before changing its files. The next reader fully verifies an interrupted base and its change history, or rebuilds an interrupted lane. A corrupt pin, a pin from the future and a gap in history require a fresh clone. A lane already at the required generation skips reading change history.

The journal checks for a file becoming a directory or a directory becoming a file. It relists the closure when a change crosses that boundary. Full capture removes obsolete leaves and prunes empty parents. A lane that spans changes to both a path and its descendant takes the full clone, preserving the base’s final shape independently of event order.

The 24 journal and lane tests passed with 126 assertions. Independent Python SHA-256 checks cover the contents after both file/directory transitions, corrupt pins and interrupted publication.
